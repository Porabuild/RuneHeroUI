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
fn agent_guide_matches_registered_scenes() {
    let guide = include_str!("../llms.txt");
    let count = |prefix: &str| {
        SCENES
            .iter()
            .filter(|(id, _)| id.starts_with(prefix))
            .count()
    };
    let shell = SCENES.iter().filter(|(id, _)| !id.contains(':')).count();
    for (n, label) in [
        (SCENES.len(), "gallery scenes"),
        (shell, "shell scenes"),
        (count("tile:"), "`tile:<slug>` scenes"),
        (count("state:"), "`state:<name>` scenes"),
        (count("focused:"), "`focused:<slug>` scenes"),
    ] {
        assert!(
            guide.contains(&format!(" {n} {label}")),
            "update llms.txt to say {n} {label}"
        );
    }
}

#[test]
fn every_scene_renders_in_light_and_dark() {
    for dark in [false, true] {
        for (id, setup) in SCENES {
            if id.starts_with("tile:") || id.starts_with("state:") || id.starts_with("focused:") {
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
    assert_eq!(crate::tiles::EXTRA_TILE_SLUGS.len(), 3);
    for slug in crate::tiles::TILE_SLUGS
        .iter()
        .chain(crate::tiles::EXTRA_TILE_SLUGS.iter())
    {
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

fn collect_unlabeled_interactive(node: &rune::rune_json::Value, out: &mut Vec<(String, String)>) {
    use rune::rune_json::Value;

    const INTERACTIVE_ROLES: &[&str] = &[
        "button",
        "checkbox",
        "switch",
        "radio",
        "slider",
        "tab",
        "text-input",
        "search-input",
        "combo-box",
        "list-box-option",
        "menu-item",
        "link",
        "spin-button",
    ];

    if let Some(role) = node.get("role").and_then(Value::as_str) {
        if INTERACTIVE_ROLES.contains(&role) {
            let name = node
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if name.is_empty() {
                let key = node
                    .get("key")
                    .and_then(Value::as_str)
                    .unwrap_or("<unkeyed>")
                    .to_owned();
                out.push((role.to_owned(), key));
            }
        }
    }
    if let Some(children) = node.get("children").and_then(Value::as_array) {
        for child in children {
            collect_unlabeled_interactive(child, out);
        }
    }
}

fn assert_finite_bounds(rt: &Runtime<GalleryState>, scene: &str, dark: bool) {
    for el in rt.elements() {
        for (idx, val) in el.rect.into_iter().enumerate() {
            assert!(
                val.is_finite(),
                "scene `{scene}` (dark={dark}) element `{:?}` has non-finite rect[{idx}]={val}",
                el.key
            );
        }
        assert!(
            el.rect[2] >= 0.0 && el.rect[3] >= 0.0,
            "scene `{scene}` (dark={dark}) element `{:?}` has negative size {:?}",
            el.key,
            el.rect
        );
    }
}

#[test]
fn a11y_and_bounds_sweep_across_all_87_scenes() {
    let mut unlabeled: Vec<(String, bool, String, String)> = Vec::new();
    let mut count = 0usize;

    for dark in [false, true] {
        for (id, setup) in SCENES {
            if !id.starts_with("tile:") && !id.starts_with("state:") {
                continue;
            }
            count += 1;
            let mut rt = build_app().headless_runtime((624.0, 361.0), Env::new(dark, 1.0));
            rt.update(|s, _| setup(s));
            settle(&mut rt);

            assert_finite_bounds(&rt, id, dark);

            let tree = rt.accessibility_json();
            let mut found = Vec::new();
            collect_unlabeled_interactive(&tree, &mut found);
            for (role, key) in found {
                unlabeled.push(((*id).to_owned(), dark, role, key));
            }
        }
    }

    assert_eq!(count, 174, "expected 87 scenes x 2 themes = 174 mounts");
    assert!(
        unlabeled.is_empty(),
        "unlabeled interactive accessibility nodes found ({}): {unlabeled:#?}",
        unlabeled.len()
    );
}

#[test]
fn keyboard_and_escape_sweep_across_interactive_and_overlay_scenes() {
    let interactive_tiles = [
        "tile:tabs",
        "tile:radiogroup",
        "tile:checkboxgroup",
        "tile:switch",
        "tile:slider",
        "tile:listbox",
        "tile:accordion",
        "tile:calendar",
        "tile:rangecalendar",
        "tile:datefield",
        "tile:timefield",
        "tile:toolbar",
        "tile:colorswatchpicker",
        "tile:colorarea",
        "tile:colorslider",
        "tile:table",
        "tile:pagination",
    ];
    let nav_keys = [
        Key::Tab,
        Key::Right,
        Key::Down,
        Key::Left,
        Key::Up,
        Key::Text(" ".to_owned()),
        Key::Enter,
    ];

    for scene_id in interactive_tiles {
        let (_, setup) = SCENES
            .iter()
            .find(|(id, _)| *id == scene_id)
            .unwrap_or_else(|| panic!("missing scene `{scene_id}`"));
        let mut rt = build_app().headless_runtime((624.0, 361.0), Env::new(false, 1.0));
        rt.update(|s, _| setup(s));
        settle(&mut rt);
        for key in &nav_keys {
            press_key(&mut rt, key.clone(), Mods::default());
            assert_finite_bounds(&rt, scene_id, false);
        }
    }

    type OverlayCheck = (&'static str, fn(&GalleryState) -> bool);
    let overlay_checks: &[OverlayCheck] = &[
        ("modal-open", |s| s.modal_open),
        ("alert-dialog-open", |s| s.alert_dialog_open),
        ("drawer-open", |s| s.drawer_open),
        ("popover-open", |s| s.popover_open),
        ("dropdown-open", |s| s.dropdown_open),
        ("select-open", |s| s.select_open),
        ("combobox-open", |s| s.combobox_open),
        ("command-palette-open", |s| s.command_palette_open),
    ];

    for (scene_id, is_open) in overlay_checks {
        let (_, setup) = SCENES
            .iter()
            .find(|(id, _)| *id == *scene_id)
            .unwrap_or_else(|| panic!("missing scene `{scene_id}`"));
        let mut rt = build_app().headless_runtime((1200.0, 800.0), Env::new(false, 1.0));
        rt.update(|s, _| setup(s));
        settle(&mut rt);
        assert!(is_open(&rt.state), "scene `{scene_id}` did not start open");
        assert_finite_bounds(&rt, scene_id, false);

        press_key(&mut rt, Key::Escape, Mods::default());
        assert_finite_bounds(&rt, scene_id, false);
        assert!(
            !is_open(&rt.state),
            "scene `{scene_id}` did not close on Escape"
        );
    }
}

#[test]
fn reduced_motion_sweep_across_animated_scenes() {
    let animated_scenes = [
        "tile:spinner",
        "tile:skeleton",
        "tile:progressbar",
        "tile:progresscircle",
        "tile:tabs",
        "tile:switch",
        "tile:slider",
        "tile:disclosure",
        "tile:accordion",
        "state:button-variants",
    ];

    for scene_id in animated_scenes {
        let (_, setup) = SCENES
            .iter()
            .find(|(id, _)| *id == scene_id)
            .unwrap_or_else(|| panic!("missing scene `{scene_id}`"));
        let mut rt = build_app().headless_runtime((624.0, 361.0), Env::new(false, 1.0));
        rt.set_system_reduced_motion(true);
        rt.update(|s, _| setup(s));
        settle(&mut rt);
        assert!(
            rt.reduced_motion(),
            "reduced_motion should remain active on `{scene_id}`"
        );
        rt.frame(0.5);
        assert_finite_bounds(&rt, scene_id, false);
    }
}

#[test]
fn apply_query_routes_theme_tile_state_and_category() {
    let mut state = GalleryState::new();

    state.apply_query("dark", "buttons", "", "", "");
    assert_eq!(state.appearance, Some(Appearance::Dark));
    assert_eq!(state.category, Category::Buttons);
    assert_eq!(state.tile, None);
    assert_eq!(state.state_tile, None);
    assert_eq!(state.component, None);

    state.apply_query("light", "", "modal", "", "");
    assert_eq!(state.appearance, Some(Appearance::Light));
    assert_eq!(state.tile, Some("modal"));
    assert_eq!(state.state_tile, None);
    assert_eq!(state.component, None);

    state.apply_query("system", "", "", "button-variants", "");
    assert_eq!(state.appearance, None);
    assert_eq!(state.tile, None);
    assert_eq!(state.state_tile, Some("button-variants"));
    assert_eq!(state.component, None);

    state.apply_query("unknown", "nonexistent", "nonexistent", "", "nonexistent");
    assert_eq!(state.appearance, None);
    assert_eq!(state.state_tile, Some("button-variants"));
    assert_eq!(state.component, None);

    state.apply_query("dark", "buttons", "", "", "slider");
    assert_eq!(state.appearance, Some(Appearance::Dark));
    assert_eq!(state.category, Category::Forms);
    assert_eq!(state.tile, None);
    assert_eq!(state.state_tile, None);
    assert_eq!(state.component, Some("slider"));

    state.apply_query("dark", "overview", "", "", "");
    assert_eq!(state.appearance, Some(Appearance::Dark));
    assert_eq!(state.category, Category::Overview);
    assert_eq!(state.tile, None);
    assert_eq!(state.state_tile, None);
    assert_eq!(state.component, None);
}

#[test]
fn focused_component_renders_all_69_slugs_cleanly() {
    assert_eq!(crate::pages::COMPONENT_SPECS.len(), 69);
    let mut rt = build_app().headless_runtime((726.0, 420.0), Env::new(true, 1.0));
    rt.update(|s, _| {
        s.embedded = true;
    });

    for &(slug, display_name, expected_cat) in crate::pages::COMPONENT_SPECS {
        rt.update(|s, _| {
            s.apply_query("dark", "", "", "", slug);
        });
        settle(&mut rt);

        assert_eq!(rt.state.component, Some(slug));
        assert_eq!(rt.state.category, expected_cat);
        assert!(
            find_el(&rt, "focused-root").is_some(),
            "missing focused-root for `{slug}` ({display_name})"
        );
        let demo_key = format!("focused-demo-{slug}");
        let demo_el = find_el(&rt, &demo_key)
            .unwrap_or_else(|| panic!("missing `{demo_key}` for `{slug}` ({display_name})"));
        assert!(
            demo_el.rect[2] > 0.0 && demo_el.rect[3] > 0.0,
            "zero-sized focused demo `{demo_key}`: {:?}",
            demo_el.rect
        );
        assert!(
            find_el(&rt, "gallery-sidebar").is_none(),
            "embedded focused mode must omit sidebar for `{slug}`"
        );
        assert!(
            find_el(&rt, "gallery-topbar").is_none(),
            "embedded focused mode must omit gallery topbar for `{slug}`"
        );
        assert!(
            find_el(&rt, "focused-topbar").is_none(),
            "embedded focused mode must omit focused topbar for `{slug}`"
        );
        assert!(
            find_el(&rt, "focused-full-category").is_none(),
            "embedded focused mode must omit Full category button for `{slug}`"
        );
    }

    // Light-mode spot check for chromeless stage.
    rt.update(|s, _| {
        s.apply_query("light", "", "", "", "commandpalette");
    });
    settle(&mut rt);
    assert!(find_el(&rt, "focused-demo-commandpalette").is_some());
    assert!(find_el(&rt, "focused-topbar").is_none());

    // Interactive chromeless smoke: CommandPalette opens on trigger click.
    rt.update(|s, _| {
        s.apply_query("dark", "", "", "", "commandpalette");
    });
    settle(&mut rt);
    click_key(&mut rt, "trigger-command-palette");
    assert!(rt.state.command_palette_open);
    assert!(find_el(&rt, "gallery-command-palette-dialog").is_some());

    // Interactive chromeless smoke: Button increments press count.
    rt.update(|s, _| {
        s.apply_query("dark", "", "", "", "button");
    });
    settle(&mut rt);
    let before = rt.state.btn_presses;
    click_key(&mut rt, "btn-Md-Primary");
    assert_eq!(rt.state.btn_presses, before + 1);

    // Strictly 1-to-1: Slider omits sibling ProgressBar/Meter elements.
    rt.update(|s, _| {
        s.apply_query("dark", "", "", "", "slider");
    });
    settle(&mut rt);
    assert!(find_el(&rt, "focused-slider").is_some());
    assert!(find_el(&rt, "focused-progress").is_none());
    assert!(find_el(&rt, "form-progress").is_none());
    assert!(find_el(&rt, "focused-meter").is_none());
    assert!(find_el(&rt, "form-meter").is_none());

    // Standalone (embedded=false) mode shows header and "Full category" escape button.
    rt.update(|s, _| {
        s.embedded = false;
        s.apply_query("dark", "", "", "", "slider");
    });
    settle(&mut rt);
    assert!(find_el(&rt, "focused-topbar").is_some());
    click_key(&mut rt, "focused-full-category");
    assert_eq!(rt.state.component, None);
    assert_eq!(rt.state.category, Category::Forms);
    assert!(find_el(&rt, "gallery-sidebar").is_some());
}

#[test]
fn topbar_never_overlaps_at_compact_and_embedded_widths() {
    let cases = [
        (610.0, 440.0, false),
        (610.0, 440.0, true),
        (778.0, 480.0, true),
        (1200.0, 800.0, false),
    ];

    for (width, height, embedded) in cases {
        let mut rt = build_app().headless_runtime((width, height), Env::new(true, 1.0));
        rt.update(|s, _| {
            s.embedded = embedded;
        });
        settle(&mut rt);

        let topbar = find_el(&rt, "gallery-topbar")
            .unwrap_or_else(|| panic!("missing topbar at {width}x{height} embedded={embedded}"));
        let title = find_el(&rt, "topbar-title-group")
            .unwrap_or_else(|| panic!("missing title at {width}x{height} embedded={embedded}"));
        let controls = find_el(&rt, "topbar-controls")
            .unwrap_or_else(|| panic!("missing controls at {width}x{height} embedded={embedded}"));

        assert!(
            topbar.rect[3] <= 72.0,
            "topbar height wrapped at {width}x{height} embedded={embedded}: {}",
            topbar.rect[3]
        );
        assert!(
            title.rect[0] + title.rect[2] <= controls.rect[0] + 1.0,
            "title overlaps controls at {width}x{height} embedded={embedded}: title_end={} controls_start={}",
            title.rect[0] + title.rect[2],
            controls.rect[0]
        );
        assert!(
            controls.rect[0] + controls.rect[2] <= width + 1.0,
            "controls clipped at {width}x{height} embedded={embedded}: controls_end={} width={width}",
            controls.rect[0] + controls.rect[2]
        );
        if embedded {
            assert!(
                find_el(&rt, "topbar-theme-toggle").is_none(),
                "embedded mode should hide duplicate theme toggle at {width}x{height}"
            );
        } else {
            assert!(
                find_el(&rt, "topbar-theme-toggle").is_some(),
                "standalone mode should render theme toggle at {width}x{height}"
            );
        }
    }
}

#[test]
fn theme_preview_and_custom_theme_spec_work() {
    let mut rt = build_app().headless_runtime((726.0, 420.0), Env::new(true, 1.0));
    rt.update(|s, _| {
        s.embedded = true;
        s.apply_query("dark", "", "", "", "theme-preview");
    });
    settle(&mut rt);

    assert_eq!(rt.state.component, Some("theme-preview"));
    assert_eq!(crate::pages::COMPONENT_SPECS.len(), 69);
    assert!(find_el(&rt, "focused-root").is_some());
    assert!(find_el(&rt, "focused-demo-theme-preview").is_some());
    assert!(find_el(&rt, "focused-theme-preview").is_some());
    assert!(find_el(&rt, "tp-btn-primary").is_some());
    assert!(find_el(&rt, "tp-btn-secondary").is_some());
    assert!(find_el(&rt, "tp-btn-outline").is_some());
    assert!(find_el(&rt, "tp-btn-ghost").is_some());
    assert!(find_el(&rt, "tp-btn-danger").is_some());
    assert!(find_el(&rt, "tp-accent-chip").is_some());
    assert!(find_el(&rt, "tp-accent-badge").is_some());
    assert!(find_el(&rt, "tp-switch").is_some());
    assert!(find_el(&rt, "tp-input").is_some());
    assert!(find_el(&rt, "tp-progress").is_some());
    assert!(find_el(&rt, "tp-alert").is_some());
    assert!(find_el(&rt, "gallery-sidebar").is_none());
    assert!(find_el(&rt, "focused-topbar").is_none());

    // Standalone (non-embedded) mode displays "Theme Studio".
    rt.update(|s, _| {
        s.embedded = false;
        s.apply_query("light", "", "", "", "theme-preview");
    });
    settle(&mut rt);
    let root = find_el(&rt, "focused-stage").expect("standalone focused-stage");
    assert_eq!(root.label.as_deref(), Some("Theme Studio"));

    // Light-mode custom theme overrides accent, radius, border_width, and vibrant_palette.
    let base_light = rt.state.build_theme(false);
    rt.update(|s, _| {
        s.apply_theme_doc(
            Some(false),
            false,
            Some(0.58),
            Some(0.22),
            Some(330.0),
            Some(14.0),
            Some(2.5),
            Some(true),
        );
    });
    settle(&mut rt);
    let custom_light = rt.state.build_theme(false);
    assert_eq!(custom_light.id.as_ref(), "custom-studio");
    assert_ne!(
        custom_light.colors.accent.color,
        base_light.colors.accent.color
    );
    assert!((custom_light.layout.radius - 14.0).abs() < f32::EPSILON);
    assert!((custom_light.layout.border_width - 2.5).abs() < f32::EPSILON);
    assert!(custom_light.colors.vibrant_palette());
    assert_ne!(
        custom_light
            .colors
            .accent
            .soft_foreground(custom_light.colors.foreground),
        base_light
            .colors
            .accent
            .soft_foreground(base_light.colors.foreground)
    );

    // Dark-mode theme-preview renders cleanly with the active custom theme.
    rt.update(|s, _| {
        s.embedded = true;
        s.apply_theme_doc(Some(true), false, None, None, None, None, None, None);
    });
    settle(&mut rt);
    assert_eq!(rt.state.appearance, Some(Appearance::Dark));
    assert!(rt.state.custom_theme.is_some());
    assert_finite_bounds(&rt, "theme-preview", true);

    // Switching components via apply_query preserves accent & custom_theme while resetting overlays/states.
    rt.update(|s, _| {
        s.accent = AccentPreset::Emerald;
        s.apply_focused_state(Some(true), Some(true), Some(true));
        s.modal_open = true;
        s.apply_query("", "", "", "", "button");
    });
    assert_eq!(rt.state.component, Some("button"));
    assert_eq!(rt.state.accent, AccentPreset::Emerald);
    assert!(rt.state.custom_theme.is_some());
    assert!(!rt.state.modal_open);
    assert!(!rt.state.focused_disabled);
    assert!(!rt.state.focused_invalid);
    assert!(!rt.state.focused_pending);

    // apply_accent clears custom_theme and switches preset; reset clears custom_theme.
    rt.update(|s, _| s.apply_accent("rose"));
    assert_eq!(rt.state.accent, AccentPreset::Rose);
    assert!(rt.state.custom_theme.is_none());

    rt.update(|s, _| {
        s.apply_theme_doc(None, false, Some(0.65), None, Some(180.0), None, None, None);
    });
    assert!(rt.state.custom_theme.is_some());
    rt.update(|s, _| {
        s.apply_theme_doc(None, true, None, None, None, None, None, None);
    });
    assert!(rt.state.custom_theme.is_none());
    assert_eq!(rt.state.accent, AccentPreset::Rose);
}

#[test]
fn focused_live_state_flags_propagate() {
    let mut rt = build_app().headless_runtime((726.0, 420.0), Env::new(true, 1.0));
    rt.update(|s, _| {
        s.embedded = true;
        s.apply_query("dark", "", "", "", "button");
    });
    settle(&mut rt);

    // Disabled flag blocks pressing Primary button.
    rt.update(|s, _| s.apply_focused_state(Some(true), None, None));
    settle(&mut rt);
    let before = rt.state.btn_presses;
    click_key(&mut rt, "btn-Md-Primary");
    assert_eq!(rt.state.btn_presses, before);

    // Pending flag switches Save button to "Saving…" and renders busy state cleanly.
    rt.update(|s, _| s.apply_focused_state(Some(false), None, Some(true)));
    settle(&mut rt);
    let save_btn = find_el(&rt, "focused-btn-pending").expect("focused-btn-pending");
    assert!(save_btn.rect[2] > 0.0);
    assert_finite_bounds(&rt, "button-pending", true);

    // Invalid flag surfaces FieldError on textfield and marks focused demos without errors.
    rt.update(|s, _| {
        s.apply_query("dark", "", "", "", "textfield");
        s.apply_focused_state(None, Some(true), None);
    });
    settle(&mut rt);
    let tree = rt.accessibility_json().to_string();
    assert!(
        tree.contains("Display name is required."),
        "expected invalid FieldError when focused_invalid=true"
    );

    // Spot-check every focused slug with all three flags enabled.
    for &(slug, _, _) in crate::pages::COMPONENT_SPECS {
        rt.update(|s, _| {
            s.apply_query("dark", "", "", "", slug);
            s.apply_focused_state(Some(true), Some(true), Some(true));
        });
        settle(&mut rt);
        assert_finite_bounds(&rt, slug, true);
    }
}

#[test]
fn every_focused_scene_renders_in_light_and_dark_with_a11y_and_bounds() {
    let expected: Vec<&'static str> = crate::pages::COMPONENT_SPECS
        .iter()
        .map(|&(slug, _, _)| slug)
        .chain(std::iter::once("theme-preview"))
        .collect();
    assert_eq!(expected.len(), 70);

    let mut unlabeled: Vec<(String, bool, String, String)> = Vec::new();
    let mut count = 0usize;

    for slug in expected {
        let scene_id = format!("focused:{slug}");
        let (_, setup) = SCENES
            .iter()
            .find(|(id, _)| *id == scene_id)
            .unwrap_or_else(|| panic!("missing scene `{scene_id}` in SCENES"));
        for dark in [false, true] {
            count += 1;
            let mut rt = build_app().headless_runtime((726.0, 420.0), Env::new(dark, 1.0));
            rt.update(|s, _| setup(s));
            settle(&mut rt);

            let root = find_el(&rt, "focused-root")
                .unwrap_or_else(|| panic!("scene `{scene_id}` (dark={dark}) missing focused-root"));
            assert!(
                (root.rect[2] - 726.0).abs() < 1.0 && (root.rect[3] - 420.0).abs() < 1.0,
                "focused-root size mismatch on `{scene_id}` (dark={dark}): {:?}",
                root.rect
            );
            let demo_key = format!("focused-demo-{slug}");
            let demo = find_el(&rt, &demo_key)
                .unwrap_or_else(|| panic!("scene `{scene_id}` (dark={dark}) missing `{demo_key}`"));
            assert!(
                demo.rect[2] > 0.0 && demo.rect[3] > 0.0,
                "zero-sized focused demo `{demo_key}` (dark={dark}): {:?}",
                demo.rect
            );
            assert_finite_bounds(&rt, &scene_id, dark);

            let tree = rt.accessibility_json();
            let mut found = Vec::new();
            collect_unlabeled_interactive(&tree, &mut found);
            for (role, key) in found {
                unlabeled.push((scene_id.clone(), dark, role, key));
            }
        }
    }

    assert_eq!(count, 140, "expected 70 focused scenes x 2 themes = 140");
    assert!(
        unlabeled.is_empty(),
        "unlabeled interactive nodes in focused scenes ({}): {unlabeled:#?}",
        unlabeled.len()
    );
}
