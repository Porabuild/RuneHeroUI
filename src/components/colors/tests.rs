//! Headless unit and `rune::{Env, Runtime}` behavior tests for HeroUI color
//! components.

use crate::core::{FieldVariant, Orientation, SizeXl};
use crate::theme::kit;
use rune::rune_json::Value;
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col};
use rune_headless::color_picker::{Hsv, Hsva};

use super::*;

fn find_a11y<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    if node.get("key").and_then(Value::as_str) == Some(key) {
        return Some(node);
    }
    node.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| find_a11y(c, key))
}

fn states_of(node: &Value) -> Vec<&str> {
    let mut states: Vec<&str> = node["states"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|&s| s != "focused")
        .collect();
    states.sort_unstable();
    states
}

fn press_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
}

#[test]
fn picker_color_round_trips_hex_rune_hsv_and_hsl() {
    for hex in [
        "#0085F5",
        "#17C964",
        "#F5A524",
        "#F31260",
        "#FFFFFF",
        "#000000",
        "#11223344",
    ] {
        let color = PickerColor::from_hex(hex).expect(hex);
        assert_eq!(color.to_hex(), hex);
        let rune_color = color.to_rune_color();
        assert_eq!(PickerColor::from_rune_color(rune_color).to_hex(), hex);
    }

    assert_eq!(PickerColor::from_hex("#f00").unwrap().to_hex(), "#FF0000");
    assert_eq!(
        PickerColor::from_hex("#0f08").unwrap().to_hex(),
        "#00FF0088"
    );
    assert!(PickerColor::from_hex("#12345").is_none());
    assert!(PickerColor::from_hex("##abcdef").is_none());
    assert!(PickerColor::from_hex("nope").is_none());

    let hsv = Hsv::from_hex("#3366ff").unwrap();
    let p = PickerColor::from_hsv(hsv);
    assert_eq!(p.to_hsv().hex(), "#3366ff");
    assert_eq!(p.to_hex(), "#3366FF");

    let hsva = Hsva::from_hex("#3366ff80").unwrap();
    assert_eq!(PickerColor::from_hsva(hsva).to_hsva().hex(), "#3366ff80");

    // HSB vs HSL saturation diverge mid-tone and round-trip cleanly.
    let base = PickerColor::hsb(210.0, 0.5, 0.6);
    assert!((base.hsl_saturation() - base.saturation).abs() > 0.05);
    for target in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let updated = base.with_hsl_saturation(target);
        assert!((updated.hsl_saturation() - target).abs() < 1e-3);
        assert!((updated.hue - base.hue).abs() < 1e-3);
    }

    // Channel formatting and parsing match HeroUI v3 conventions.
    let accent = PickerColor::from_hex("#0085F5").unwrap();
    assert_eq!(
        format_channel_value(accent, ColorChannel::Hue, ColorSpace::Hsb),
        "207°"
    );
    assert_eq!(
        parse_color_input(accent, Some(ColorChannel::Hue), ColorSpace::Hsb, "180°")
            .unwrap()
            .hue
            .round() as u16,
        180
    );
    assert!(
        parse_color_input(
            accent,
            Some(ColorChannel::Saturation),
            ColorSpace::Hsb,
            "NaN"
        )
        .is_none()
    );
    assert_eq!(
        format_channel_value(accent.with_alpha(0.5), ColorChannel::Alpha, ColorSpace::Hsb),
        "50%"
    );
}

#[test]
fn color_swatch_exposes_name_shape_size_and_transparency() {
    let accent = PickerColor::from_hex("#0085F5").unwrap();
    assert_eq!(
        ColorSwatch::new(accent)
            .color_name("Ocean Blue")
            .aria_label("Brand")
            .accessible_name(),
        "Ocean Blue, Brand"
    );
    assert_eq!(
        ColorSwatch::new(accent.with_alpha(0.0)).accessible_name(),
        "Transparent"
    );

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(false);
        let c = PickerColor::from_hex("#0085F5").unwrap();
        col()
            .padding(8.0)
            .gap(8.0)
            .child(
                ColorSwatch::new(c)
                    .key("sw-opaque")
                    .size(SizeXl::Md)
                    .shape(ColorSwatchShape::Circle)
                    .build(k),
            )
            .child(
                ColorSwatch::new(c.with_alpha(0.5))
                    .key("sw-alpha")
                    .size(SizeXl::Lg)
                    .shape(ColorSwatchShape::Square)
                    .build(k),
            )
    }

    let mut rt = Runtime::new((), view, (200.0, 120.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    let tree = rt.accessibility_json();
    let opaque = find_a11y(&tree, "sw-opaque").expect("opaque swatch");
    assert_eq!(opaque["role"], "image");
    assert_eq!(opaque["name"], "#0085F5");

    let alpha = find_a11y(&tree, "sw-alpha").expect("alpha swatch");
    assert_eq!(alpha["role"], "image");
    assert_eq!(alpha["name"], "#0085F580");
}

#[test]
fn color_swatch_picker_selects_enabled_items_and_skips_disabled() {
    struct App {
        selected: PickerColor,
        changes: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let palette = ["#0085F5", "#17C964", "#F5A524"]
            .into_iter()
            .filter_map(PickerColor::from_hex);
        col().padding(8.0).child(
            ColorSwatchPicker::new("swp", palette)
                .label("Palette")
                .value(s.selected)
                .disabled_indices([2])
                .on_change(|s: &mut App, color| {
                    s.selected = color;
                    s.changes += 1;
                })
                .build(k),
        )
    }

    let initial = PickerColor::from_hex("#0085F5").unwrap();
    let mut rt = Runtime::new(
        App {
            selected: initial,
            changes: 0,
        },
        view,
        (240.0, 100.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let tree = rt.accessibility_json();
    let group = find_a11y(&tree, "swp").expect("swatch picker group");
    assert_eq!(group["role"], "radio-group");
    assert!(states_of(find_a11y(&tree, "swatch-0").unwrap()).contains(&"checked"));

    let els = rt.elements();
    let green = els
        .iter()
        .find(|e| e.key.as_deref() == Some("swatch-1"))
        .unwrap()
        .rect;
    let amber = els
        .iter()
        .find(|e| e.key.as_deref() == Some("swatch-2"))
        .unwrap()
        .rect;

    rt.pointer_down(green[0] + 8.0, green[1] + 8.0);
    rt.pointer_up(green[0] + 8.0, green[1] + 8.0);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.selected.to_hex(), "#17C964");
    assert_eq!(rt.state.changes, 1);

    rt.pointer_down(amber[0] + 8.0, amber[1] + 8.0);
    rt.pointer_up(amber[0] + 8.0, amber[1] + 8.0);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.selected.to_hex(), "#17C964");
    assert_eq!(rt.state.changes, 1);
}

#[test]
fn color_area_supports_pointer_drag_and_keyboard_stepping() {
    struct App {
        color: PickerColor,
        commits: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(8.0).child(
            ColorArea::new("area", s.color)
                .size(200.0, 200.0)
                .on_change(|s: &mut App, c| s.color = c)
                .on_change_end(|s: &mut App, _| s.commits += 1)
                .build(k),
        )
    }

    let mut rt = Runtime::new(
        App {
            color: PickerColor::hsb(200.0, 0.5, 0.5),
            commits: 0,
        },
        view,
        (240.0, 240.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let area_rect = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("area"))
        .unwrap()
        .rect;

    rt.pointer_down(area_rect[0] + 150.0, area_rect[1] + 50.0);
    rt.pointer_up(area_rect[0] + 150.0, area_rect[1] + 50.0);
    rt.frame(1.0 / 60.0);
    assert!((rt.state.color.saturation - 0.75).abs() < 0.05);
    assert!((rt.state.color.brightness - 0.75).abs() < 0.05);
    assert_eq!(rt.state.commits, 1);

    let before_s = rt.state.color.saturation;
    rt.update(|_, tx| tx.focus("area", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Right);
    assert!(rt.state.color.saturation > before_s);
    assert_eq!(rt.state.commits, 2);
}

#[test]
fn color_slider_adjusts_channels_and_supports_vertical_alpha() {
    struct App {
        color: PickerColor,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .padding(8.0)
            .gap(12.0)
            .child(
                ColorSlider::new("hue", s.color, ColorChannel::Hue)
                    .length(220.0)
                    .show_label(true)
                    .on_change(|s: &mut App, c| s.color = c)
                    .build(k),
            )
            .child(
                ColorSlider::new("alpha", s.color, ColorChannel::Alpha)
                    .orientation(Orientation::Vertical)
                    .length(120.0)
                    .show_label(false)
                    .on_change(|s: &mut App, c| s.color = c)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(
        App {
            color: PickerColor::from_hex("#0085F5").unwrap(),
        },
        view,
        (260.0, 220.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let tree = rt.accessibility_json();
    let hue_root = find_a11y(&tree, "hue").expect("hue slider wrapper");
    let hue_track = find_a11y(hue_root, "track").expect("hue track slider");
    assert_eq!(hue_track["role"], "slider");
    assert_eq!(hue_track["value"], "207°");

    let track_rect = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("track"))
        .unwrap()
        .rect;
    rt.pointer_down(track_rect[0] + 10.0, track_rect[1] + 10.0);
    rt.pointer_up(track_rect[0] + 10.0, track_rect[1] + 10.0);
    rt.frame(1.0 / 60.0);
    assert!(rt.state.color.hue < 5.0);

    rt.update(|_, tx| tx.focus("alpha", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Home);
    assert!(rt.state.color.alpha < 0.01);
    press_key(&mut rt, Key::End);
    assert!((rt.state.color.alpha - 1.0).abs() < 0.01);
}

#[test]
fn color_field_validates_hex_and_steps_channel() {
    struct App {
        hex: TextEdit,
        hue_text: TextEdit,
        color: PickerColor,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .padding(8.0)
            .gap(12.0)
            .child(
                ColorField::new(&s.hex)
                    .key("cf-hex")
                    .label("Color")
                    .variant(FieldVariant::Primary)
                    .validate_input(true)
                    .on_edit(|s: &mut App| &mut s.hex)
                    .build(k),
            )
            .child(
                ColorField::new(&s.hue_text)
                    .key("cf-hue")
                    .label("Hue")
                    .value(s.color)
                    .channel(ColorChannel::Hue)
                    .variant(FieldVariant::Secondary)
                    .on_edit(|s: &mut App| &mut s.hue_text)
                    .on_step_channel(|s: &mut App, next| s.color = next)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(
        App {
            hex: TextEdit::new("not-a-color"),
            hue_text: TextEdit::new("207"),
            color: PickerColor::from_hex("#0085F5").unwrap(),
        },
        view,
        (300.0, 200.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let tree = rt.accessibility_json();
    let hex_field = find_a11y(&tree, "cf-hex").expect("hex field");
    let hex_input = find_a11y(hex_field, "input").expect("hex input");
    assert!(states_of(hex_input).contains(&"invalid"));

    assert!(
        ColorField::parse_text(PickerColor::default(), None, ColorSpace::Hsb, "#0085F5").is_some()
    );
    assert!(
        ColorField::parse_text(PickerColor::default(), None, ColorSpace::Hsb, "invalid").is_none()
    );
}

#[test]
fn color_picker_toggles_popover_and_closes_on_escape() {
    struct App {
        color: PickerColor,
        open: bool,
        hex: TextEdit,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let swatches = ["#0085F5", "#17C964"]
            .into_iter()
            .filter_map(PickerColor::from_hex);
        let root = col().padding(16.0).child(
            ColorPicker::new("cp", s.color)
                .label("Accent")
                .open(s.open)
                .show_alpha(true)
                .hex_field(&s.hex)
                .swatches(swatches)
                .on_toggle(|s: &mut App| s.open = !s.open)
                .on_close(|s: &mut App| s.open = false)
                .on_change(|s: &mut App, c| s.color = c)
                .build(k, &mut layer),
        );
        rune_kit::root(root, layer)
    }

    let mut rt = Runtime::new(
        App {
            color: PickerColor::from_hex("#0085F5").unwrap(),
            open: false,
            hex: TextEdit::new("#0085F5"),
        },
        view,
        (400.0, 500.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let trigger_el = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("cp/trigger"))
        .expect("picker trigger");
    let tr = trigger_el.rect;
    rt.pointer_down(tr[0] + 10.0, tr[1] + 10.0);
    rt.pointer_up(tr[0] + 10.0, tr[1] + 10.0);
    rt.frame(1.0 / 60.0);
    assert!(rt.state.open);

    let tree = rt.accessibility_json();
    assert!(find_a11y(&tree, "cp/area").is_some());
    assert!(find_a11y(&tree, "cp/hue").is_some());
    assert!(find_a11y(&tree, "cp/alpha").is_some());
    assert!(find_a11y(&tree, "cp/field").is_some());
    assert!(find_a11y(&tree, "cp/swatches").is_some());

    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
}

#[test]
fn color_picker_keyboard_slider_field_and_escape() {
    struct App {
        color: PickerColor,
        open: bool,
        hex: TextEdit,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let el = col().padding(16.0).child(
            ColorPicker::new("kcp", s.color)
                .label("Accent")
                .open(s.open)
                .show_alpha(true)
                .hex_field(&s.hex)
                .on_toggle(|s: &mut App| s.open = !s.open)
                .on_close(|s: &mut App| s.open = false)
                .on_change(|s: &mut App, c| {
                    s.color = c;
                    s.hex = TextEdit::new(c.to_hex());
                })
                .build(k, &mut layer),
        );
        rune_kit::root(el, layer)
    }

    let initial = PickerColor::from_hex("#0085F5").expect("valid hex");
    let mut rt = Runtime::new(
        App {
            color: initial,
            open: true,
            hex: TextEdit::new("#0085F5"),
        },
        view,
        (400.0, 520.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    // Focus the hue slider and step hue upward with ArrowRight.
    let hue_before = rt.state.color.hue;
    rt.update(|_, tx| tx.focus("kcp/hue", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Right);
    assert!(
        (rt.state.color.hue - hue_before).abs() > 0.01,
        "ArrowRight on kcp/hue should shift hue (before={hue_before}, after={})",
        rt.state.color.hue
    );

    // Focus the 2D color area and adjust saturation/brightness with ArrowLeft.
    let color_before_area = rt.state.color;
    rt.update(|_, tx| tx.focus("kcp/area", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Left);
    assert_ne!(rt.state.color, color_before_area);

    // Escape closes the open ColorPicker popover.
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
}
