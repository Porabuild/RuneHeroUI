//! Headless Rune runtime tests for all display components.

use crate::core::{Color, Orientation, Prominence, Size, SizeXl};
use crate::theme::{IconName, SkeletonAnimation, kit, role_color, surface_bg};
use rune::{Cx, El, Env, Pixels, Runtime, col, el, row, text};

use super::*;
use crate::components::common::{hero_tokens, soft_bg_for_role, soft_fg_for_role};

fn by_path<'a>(els: &'a [rune::ElementInfo], suffix: &str) -> &'a rune::ElementInfo {
    els.iter()
        .find(|e| e.path.ends_with(suffix))
        .unwrap_or_else(|| {
            let paths: Vec<_> = els.iter().map(|e| e.path.as_str()).collect();
            panic!("missing element ending with {suffix:?}; available: {paths:?}");
        })
}

fn find_a11y<'a>(v: &'a rune::rune_json::Value, key: &str) -> Option<&'a rune::rune_json::Value> {
    if v["key"] == key {
        return Some(v);
    }
    v["children"]
        .as_array()?
        .iter()
        .find_map(|child| find_a11y(child, key))
}

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn approx_color(a: rune::Color, b: rune::Color) -> bool {
    (a.r - b.r).abs() < 1e-3
        && (a.g - b.g).abs() < 1e-3
        && (a.b - b.b).abs() < 1e-3
        && (a.a - b.a).abs() < 1e-3
}

fn press_key<S: 'static>(rt: &mut Runtime<S>, path_suffix: &str) {
    let rect = rt
        .elements()
        .into_iter()
        .find(|e| e.path.ends_with(path_suffix))
        .unwrap_or_else(|| panic!("missing press target {path_suffix:?}"))
        .rect;
    let x = rect[0] + rect[2] * 0.5;
    let y = rect[1] + rect[3] * 0.5;
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

#[test]
fn surface_renders_prominence_tokens_border_and_radius_in_light_and_dark() {
    fn view(dark: &bool, _: &mut Cx<bool>) -> El {
        let k = kit(*dark);
        col()
            .w(320.0)
            .gap(8.0)
            .child(
                Surface::new()
                    .key("s-def")
                    .variant(Prominence::Default)
                    .padding(12.0)
                    .child(text("Default"))
                    .build(k),
            )
            .child(
                Surface::new()
                    .key("s-zero")
                    .variant(Prominence::Default)
                    .bordered(0.0)
                    .elevated(true)
                    .child(text("Default zero border"))
                    .build(k),
            )
            .child(
                Surface::new()
                    .key("s-sec")
                    .variant(SurfaceVariant::Secondary)
                    .elevated(true)
                    .bordered(2.0)
                    .child(text("Secondary"))
                    .build(k),
            )
            .child(
                Surface::new()
                    .key("s-ter")
                    .variant(Prominence::Tertiary)
                    .radius(16.0)
                    .child(text("Tertiary"))
                    .build(k),
            )
            .child(
                Surface::new()
                    .key("s-tr")
                    .variant(Prominence::Transparent)
                    .child(text("Transparent"))
                    .build(k),
            )
    }

    for dark in [false, true] {
        let mut rt = Runtime::new(dark, view, (400.0, 400.0), Env::new(dark, 1.0));
        rt.frame(0.0);
        let els = rt.elements();
        let theme = &hero_tokens(kit(dark)).theme;

        let s_def = by_path(&els, "s-def");
        let s_zero = by_path(&els, "s-zero");
        let s_sec = by_path(&els, "s-sec");
        let s_ter = by_path(&els, "s-ter");
        let s_tr = by_path(&els, "s-tr");

        assert!(approx_color(
            s_def.fill,
            surface_bg(theme, Prominence::Default)
        ));
        assert!(approx_color(
            s_sec.fill,
            surface_bg(theme, Prominence::Secondary)
        ));
        assert!(approx_color(
            s_ter.fill,
            surface_bg(theme, Prominence::Tertiary)
        ));
        assert!(approx_color(
            s_tr.fill,
            surface_bg(theme, Prominence::Transparent)
        ));
        assert!(approx(
            s_def.radius,
            theme.layout.capped(theme.layout.radius_xl())
        ));
        assert_eq!(s_def.border_color, Some(theme.colors.border));
        assert_eq!(s_zero.border_color, Some(theme.colors.border));
        assert!(approx(s_ter.radius, 16.0));
        assert!(approx(
            s_sec.radius,
            theme.layout.capped(theme.layout.radius_xl())
        ));
        assert_eq!(s_sec.border_color, Some(theme.colors.border));
        // Border with `.border_layout()` reserves layout space inside `inset`.
        assert!(s_sec.inset[0] >= 2.0);
        assert!(s_def.inset[0] >= 12.0);
    }
}

#[test]
fn card_supports_slots_variants_and_elevated_metrics() {
    fn view(dark: &bool, _: &mut Cx<bool>) -> El {
        let k = kit(*dark);
        let card = Card::new()
            .key("card")
            .variant(CardVariant::Secondary)
            .w(280.0)
            .role("article")
            .label("Project card")
            .header(
                CardHeader::new()
                    .key("header")
                    .child(CardTitle::new("RuneHeroUI").key("title").build(k))
                    .child(
                        CardDescription::new("Elevated surface card.")
                            .key("desc")
                            .build(k),
                    )
                    .build(k),
            )
            .content(
                CardContent::new()
                    .key("content")
                    .child(text("Body copy").key("body"))
                    .build(k),
            )
            .footer(
                CardFooter::new()
                    .key("footer")
                    .child(text("Footer action").key("action"))
                    .build(k),
            )
            .build(k);
        col().w(360.0).child(card)
    }

    for dark in [false, true] {
        let mut rt = Runtime::new(dark, view, (400.0, 320.0), Env::new(dark, 1.0));
        rt.frame(0.0);
        let els = rt.elements();
        let theme = &hero_tokens(kit(dark)).theme;

        let card = by_path(&els, "card");
        assert!(approx(card.rect[2], 280.0));
        assert!(approx(
            card.radius,
            theme.layout.capped(theme.layout.radius_3xl())
        ));
        assert!(approx_color(
            card.fill,
            surface_bg(theme, Prominence::Secondary)
        ));
        assert_eq!(card.role, "article");
        assert_eq!(card.label.as_deref(), Some("Project card"));

        let title = by_path(&els, "card/header/title");
        let desc = by_path(&els, "card/header/desc");
        assert_eq!(title.text.as_deref(), Some("RuneHeroUI"));
        assert!(approx_color(
            title.text_color.expect("title color"),
            theme.colors.foreground
        ));
        assert_eq!(desc.text.as_deref(), Some("Elevated surface card."));
        assert!(approx_color(
            desc.text_color.expect("desc color"),
            theme.colors.muted
        ));

        let header = by_path(&els, "card/header");
        let content = by_path(&els, "card/content");
        let footer = by_path(&els, "card/footer");
        assert!(header.rect[1] < content.rect[1]);
        assert!(content.rect[1] < footer.rect[1]);
    }
}

#[test]
fn typography_headings_text_and_code_match_metrics_and_a11y() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(false);
        col()
            .w(360.0)
            .gap(8.0)
            .child(Heading::h1("Title").key("h1").build(k))
            .child(
                Heading::new(HeadingLevel::H4, "Section")
                    .key("h4")
                    .color(TextColor::Muted)
                    .align(TextAlign::Center)
                    .build(k),
            )
            .child(
                Text::new("Body copy")
                    .key("body")
                    .size(TextSize::Sm)
                    .color(TextColor::Role(Color::Accent))
                    .weight(TextWeight::Medium)
                    .build(k),
            )
            .child(Code::new("cargo test").key("code").build(k))
    }

    let mut rt = Runtime::new((), view, (400.0, 320.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let els = rt.elements();
    let tree = rt.accessibility_json();
    let theme = &hero_tokens(kit(false)).theme;

    let h1 = by_path(&els, "h1");
    assert_eq!(h1.role, "heading");
    let h1_style = h1.text_style.as_ref().expect("h1 text_style");
    assert!(approx(h1_style.size, 36.0));
    assert!(approx(h1_style.line_height, 40.0));
    assert!(approx(h1_style.weight, 600.0));
    assert_eq!(find_a11y(&tree, "h1").expect("h1 a11y")["level"], 1);
    assert_eq!(find_a11y(&tree, "h4").expect("h4 a11y")["level"], 4);

    let body = by_path(&els, "body");
    let body_style = body.text_style.as_ref().expect("body text_style");
    assert!(approx(body_style.size, 14.0));
    assert!(approx(body_style.line_height, 24.0));
    assert!(approx(body_style.weight, 500.0));
    assert!(approx_color(
        body.text_color.expect("body color"),
        soft_fg_for_role(theme, Color::Accent)
    ));

    let code = by_path(&els, "code");
    assert!(approx_color(code.fill, theme.colors.default.color));
    assert!(approx(
        code.radius,
        theme.layout.capped(theme.layout.radius_md())
    ));
}

#[test]
fn separator_exposes_role_orientation_and_variant_colors() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(false);
        col().child(
            col()
                .w(240.0)
                .gap(8.0)
                .child(Separator::new().key("sep-h").build(k))
                .child(
                    row().h(40.0).child(
                        Separator::new()
                            .key("sep-v")
                            .orientation(Orientation::Vertical)
                            .variant(SeparatorVariant::Secondary)
                            .thickness(2.0)
                            .build(k),
                    ),
                )
                .child(
                    Separator::new()
                        .key("sep-t")
                        .variant(SeparatorVariant::Tertiary)
                        .decorative(true)
                        .build(k),
                ),
        )
    }

    let mut rt = Runtime::new((), view, (300.0, 200.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let els = rt.elements();
    let tree = rt.accessibility_json();
    let theme = &hero_tokens(kit(false)).theme;

    let sep_h = by_path(&els, "sep-h");
    let sep_v = by_path(&els, "sep-v");
    let sep_t = by_path(&els, "sep-t");

    assert_eq!(sep_h.role, "separator");
    assert!(approx(sep_h.rect[2], 240.0));
    assert!(approx(sep_h.rect[3], 1.0));
    assert!(approx_color(sep_h.fill, theme.colors.separator));

    assert_eq!(sep_v.role, "separator");
    assert!(approx(sep_v.rect[2], 2.0));
    assert!(approx(sep_v.rect[3], 40.0));
    assert!(approx_color(sep_v.fill, theme.colors.separator_secondary()));

    assert!(approx_color(sep_t.fill, theme.colors.separator_tertiary()));
    assert!(find_a11y(&tree, "sep-t").is_none());

    let h_a11y = find_a11y(&tree, "sep-h").expect("sep-h a11y");
    assert_eq!(h_a11y["role"], "splitter");
    assert_eq!(h_a11y["orientation"], "horizontal");
    let v_a11y = find_a11y(&tree, "sep-v").expect("sep-v a11y");
    assert_eq!(v_a11y["orientation"], "vertical");
}

#[test]
fn skeleton_sizes_lines_and_animation_modes() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(true);
        col().child(
            col()
                .w(240.0)
                .gap(10.0)
                .child(
                    Skeleton::new()
                        .key("shimmer")
                        .size(160.0, 20.0)
                        .animation(SkeletonAnimation::Shimmer)
                        .build(k),
                )
                .child(
                    Skeleton::new()
                        .key("pulse")
                        .circle(32.0)
                        .animation(SkeletonAnimation::Pulse)
                        .build(k),
                )
                .child(
                    Skeleton::new()
                        .key("static")
                        .lines(3)
                        .animation(SkeletonAnimation::None)
                        .build(k),
                ),
        )
    }

    let mut rt = Runtime::new((), view, (300.0, 240.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let els = rt.elements();
    let tree = rt.accessibility_json();

    let shimmer = by_path(&els, "shimmer");
    assert!(approx(shimmer.rect[2], 160.0));
    assert!(approx(shimmer.rect[3], 20.0));
    assert!(find_a11y(&tree, "shimmer").is_none());

    let pulse = by_path(&els, "pulse");
    assert!(approx(pulse.rect[2], 32.0));
    assert!(approx(pulse.rect[3], 32.0));
    assert!(approx(pulse.radius, 16.0));

    let line0 = by_path(&els, "static/line-0");
    let line2 = by_path(&els, "static/line-2");
    assert!(approx(line0.rect[2], 240.0));
    assert!(approx(line2.rect[2], 144.0));
}

#[test]
fn spinner_and_hero_icon_expose_roles_sizes_and_colors() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(false);
        row()
            .gap(12.0)
            .child(
                Spinner::new()
                    .key("spin")
                    .size(SizeXl::Lg)
                    .color(Color::Success)
                    .label("Saving")
                    .build(k),
            )
            .child(
                HeroIcon::new(IconName::Bell)
                    .key("icon-labelled")
                    .size(Size::Lg)
                    .role_color(Color::Warning)
                    .label("Notifications")
                    .build(k),
            )
            .child(
                HeroIcon::new(IconName::Check)
                    .key("icon-decor")
                    .size_px(22.0)
                    .build(k),
            )
    }

    let mut rt = Runtime::new((), view, (240.0, 120.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let els = rt.elements();
    let tree = rt.accessibility_json();

    let spin = by_path(&els, "spin");
    assert_eq!(spin.role, "status");
    assert_eq!(spin.label.as_deref(), Some("Saving"));
    assert!(approx(spin.rect[2], 32.0));
    assert!(approx(spin.rect[3], 32.0));

    let labelled = by_path(&els, "icon-labelled");
    assert_eq!(labelled.role, "img");
    assert_eq!(labelled.label.as_deref(), Some("Notifications"));
    assert!(approx(labelled.rect[2], 20.0));
    assert_eq!(
        find_a11y(&tree, "icon-labelled").expect("icon a11y")["role"],
        "image"
    );

    let decor = by_path(&els, "icon-decor");
    assert!(approx(decor.rect[2], 22.0));
    assert!(find_a11y(&tree, "icon-decor").is_none());
}

#[test]
fn scroll_shadow_bounds_height_and_renders_edge_overlays() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(false);
        let auto_items = (0..10).map(|i| el().size(180.0, 36.0).key(format!("a-{i}")));
        let fixed_items = (0..10).map(|i| el().size(180.0, 36.0).key(format!("f-{i}")));
        row()
            .gap(12.0)
            .child(
                ScrollShadow::new()
                    .key("auto")
                    .w(200.0)
                    .max_h(120.0)
                    .children(auto_items)
                    .build(k),
            )
            .child(
                ScrollShadow::new()
                    .key("fixed")
                    .w(200.0)
                    .h(120.0)
                    .size(28.0)
                    .visibility(ScrollShadowVisibility::Both)
                    .children(fixed_items)
                    .build(k),
            )
    }

    let mut rt = Runtime::new((), view, (460.0, 200.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let els = rt.elements();

    let auto_box = by_path(&els, "auto");
    assert!(approx(auto_box.rect[3], 120.0));
    let fixed_box = by_path(&els, "fixed");
    assert!(approx(fixed_box.rect[3], 120.0));
    let top = by_path(&els, "fixed/fade-top");
    let bottom = by_path(&els, "fixed/fade-bottom");
    assert!(approx(top.rect[3], 28.0));
    assert!(approx(bottom.rect[3], 28.0));
}

#[test]
fn alert_uses_surface_bg_status_text_and_handles_dismiss() {
    #[derive(Default)]
    struct State {
        dismissed: bool,
    }

    fn view(state: &State, _: &mut Cx<State>) -> El {
        let k = kit(false);
        if state.dismissed {
            return col().child(text("Dismissed").key("done"));
        }
        col().w(360.0).child(
            Alert::new("Heads up")
                .key("alert")
                .status(AlertStatus::Danger)
                .description("Changes were not saved.")
                .on_dismiss(|s: &mut State| s.dismissed = true)
                .build(k),
        )
    }

    let mut rt = Runtime::new(State::default(), view, (400.0, 200.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let els = rt.elements();
    let tree = rt.accessibility_json();
    let theme = &hero_tokens(kit(false)).theme;

    let root = by_path(&els, "alert");
    assert_eq!(root.role, "alert");
    assert_eq!(root.label.as_deref(), Some("Heads up"));
    assert!(approx_color(root.fill, theme.colors.surface.background));
    assert_eq!(
        find_a11y(&tree, "alert").expect("alert a11y")["role"],
        "alert"
    );

    let title = by_path(&els, "alert/content/title");
    assert!(approx_color(
        title.text_color.expect("title color"),
        soft_fg_for_role(theme, Color::Danger)
    ));
    let desc = by_path(&els, "alert/content/description");
    assert!(approx_color(
        desc.text_color.expect("desc color"),
        theme.colors.muted
    ));

    let close = by_path(&els, "alert/close");
    assert_eq!(close.role, "button");
    assert_eq!(close.label.as_deref(), Some("Close"));

    assert!(!rt.state.dismissed);
    press_key(&mut rt, "alert/close");
    assert!(rt.state.dismissed);
    assert_eq!(
        by_path(&rt.elements(), "done").text.as_deref(),
        Some("Dismissed")
    );
}

#[test]
fn avatar_and_avatar_group_handle_initials_pixels_inheritance_and_overflow() {
    assert_eq!(Avatar::initials("Ada Lovelace"), "AL");
    assert_eq!(Avatar::initials("Grace"), "G");
    assert_eq!(Avatar::initials("   "), "?");

    let view = |dark: &bool, _: &mut Cx<bool>| {
        let k = kit(*dark);
        let px_handle = Pixels::from_rgba(2, 2, vec![255; 16]);
        let theme = &hero_tokens(k).theme;
        col()
            .gap(12.0)
            .child(
                Avatar::new()
                    .key("single")
                    .name("Ada Lovelace")
                    .size(AvatarSize::Lg)
                    .color(Color::Success)
                    .variant(AvatarVariant::Soft)
                    .ring(2.0, role_color(theme, Color::Success).color)
                    .build(k),
            )
            .child(
                Avatar::new()
                    .key("solid-accent")
                    .name("Grace Hopper")
                    .color(Color::Accent)
                    .build(k),
            )
            .child(
                Avatar::new()
                    .key("photo")
                    .name("Alan Turing")
                    .pixels(&px_handle)
                    .build(k),
            )
            .child(
                AvatarGroup::new()
                    .key("group")
                    .size(AvatarSize::Sm)
                    .max(2)
                    .overlap(AvatarGroupOverlap::Ring)
                    .seam_color(theme.colors.surface.background)
                    .child(Avatar::new().key("a1").name("One"))
                    .child(Avatar::new().key("a2").name("Two").size(AvatarSize::Lg))
                    .child(Avatar::new().key("a3").name("Three"))
                    .child(Avatar::new().key("a4").name("Four"))
                    .build(k),
            )
            .child(
                Card::new()
                    .key("default-card")
                    .child(text("Nested"))
                    .build(k),
            )
            .child(Alert::new("Dark check").key("dark-alert").build(k))
    };

    for dark in [false, true] {
        let mut rt = Runtime::new(dark, view, (400.0, 400.0), Env::new(dark, 1.0));
        rt.frame(0.0);
        let els = rt.elements();
        let tree = rt.accessibility_json();
        let theme = &hero_tokens(kit(dark)).theme;

        let single = by_path(&els, "single");
        assert_eq!(single.role, "img");
        assert_eq!(single.label.as_deref(), Some("Ada Lovelace"));
        assert!(approx(single.rect[2], 48.0));
        assert!(approx(single.radius, 24.0));
        assert!(approx_color(
            single.fill,
            soft_bg_for_role(theme, Color::Success)
        ));
        assert_eq!(by_path(&els, "single/initials").text.as_deref(), Some("AL"));
        assert_eq!(
            find_a11y(&tree, "single").expect("single a11y")["role"],
            "image"
        );

        let solid = by_path(&els, "solid-accent");
        let accent = role_color(theme, Color::Accent);
        assert!(approx_color(solid.fill, accent.color));
        assert!(approx_color(
            by_path(&els, "solid-accent/initials")
                .text_color
                .expect("solid initials color"),
            accent.foreground
        ));

        let photo = by_path(&els, "photo");
        assert_eq!(photo.role, "img");
        assert!(approx(photo.rect[2], 40.0));
        assert!(els.iter().any(|e| e.path.ends_with("photo/image")));

        let a1 = by_path(&els, "group/a1");
        let a2 = by_path(&els, "group/a2");
        let count = by_path(&els, "group/count");
        let count_text = by_path(&els, "group/count/count-text");
        // `a1` inherits group's Sm (32); `a2` keeps its explicit Lg (48).
        assert!(approx(a1.rect[2], 32.0));
        assert!(approx(a2.rect[2], 48.0));
        // Stacked overlap on Sm defaults to 6 pt so two-letter initials breathe.
        assert!(approx(a2.rect[0], a1.rect[0] + a1.rect[2] - 6.0));
        assert!(approx(count.rect[2], 32.0));
        assert_eq!(count.label.as_deref(), Some("2 more"));
        assert!(approx_color(
            count_text.text_color.expect("count text color"),
            theme.colors.default.foreground
        ));
        assert!(els.iter().all(|e| !e.path.ends_with("group/a3")));

        let default_card = by_path(&els, "default-card");
        let dark_alert = by_path(&els, "dark-alert");
        if dark {
            assert_eq!(default_card.border_color, Some(theme.colors.border));
            assert_eq!(dark_alert.border_color, Some(theme.colors.border));
        } else {
            assert_eq!(default_card.border_color, None);
            assert_eq!(dark_alert.border_color, None);
        }
    }
}

#[test]
fn skeleton_and_spinner_advance_frames_and_calm_under_reduced_motion() {
    fn view(dark: &bool, _: &mut Cx<bool>) -> El {
        let k = kit(*dark);
        col()
            .w(240.0)
            .gap(12.0)
            .child(
                Skeleton::new()
                    .key("shimmer")
                    .size(160.0, 20.0)
                    .animation(SkeletonAnimation::Shimmer)
                    .build(k),
            )
            .child(
                Skeleton::new()
                    .key("pulse")
                    .size(160.0, 20.0)
                    .animation(SkeletonAnimation::Pulse)
                    .build(k),
            )
            .child(Spinner::new().key("spin").size(SizeXl::Md).build(k))
    }

    for dark in [false, true] {
        // Active motion: shimmer gate opens, shimmer/pulse/spinner advance phases.
        let mut rt = Runtime::new(dark, view, (280.0, 200.0), Env::new(dark, 1.0));
        rt.set_system_reduced_motion(false);
        rt.frame(0.0);
        let els0 = rt.elements();
        let gate0 = by_path(&els0, "shimmer/sheen-gate").opacity;
        let sheen0 = by_path(&els0, "shimmer/sheen-gate/sheen")
            .loop_phase
            .expect("shimmer loop phase");
        let pulse0 = by_path(&els0, "pulse")
            .loop_phase
            .expect("pulse loop phase");
        let spin0 = by_path(&els0, "spin/#1")
            .loop_phase
            .expect("spinner arc loop phase");
        assert!(approx(gate0, 0.0));

        for _ in 0..7 {
            rt.frame(0.05);
        }
        let els1 = rt.elements();
        let gate1 = by_path(&els1, "shimmer/sheen-gate").opacity;
        let sheen1 = by_path(&els1, "shimmer/sheen-gate/sheen")
            .loop_phase
            .expect("shimmer loop phase");
        let pulse1 = by_path(&els1, "pulse")
            .loop_phase
            .expect("pulse loop phase");
        let spin1 = by_path(&els1, "spin/#1")
            .loop_phase
            .expect("spinner arc loop phase");
        assert!(approx(gate1, 1.0));
        assert!(sheen1 > sheen0);
        assert!(pulse1 > pulse0);
        assert!((spin1 - spin0).abs() > 0.01);

        for _ in 0..7 {
            rt.frame(0.05);
        }
        let els2 = rt.elements();
        let sheen2 = by_path(&els2, "shimmer/sheen-gate/sheen")
            .loop_phase
            .expect("shimmer loop phase");
        let pulse2_el = by_path(&els2, "pulse");
        assert!(sheen2 > sheen1);
        assert!(pulse2_el.loop_phase.expect("pulse loop phase") > pulse1);
        assert!(pulse2_el.opacity < 0.95);

        // Reduced motion: shimmer gate stays completely hidden (no frozen streak),
        // pulse stays at opacity 1.0, and spinner holds phase 0.0.
        let mut reduced = Runtime::new(dark, view, (280.0, 200.0), Env::new(dark, 1.0));
        reduced.set_system_reduced_motion(true);
        for dt in [0.0, 0.05, 0.05, 0.05, 0.05, 0.05, 0.05, 0.05] {
            reduced.frame(dt);
            let els = reduced.elements();
            assert!(approx(by_path(&els, "shimmer/sheen-gate").opacity, 0.0));
            let pulse = by_path(&els, "pulse");
            assert!(approx(pulse.opacity, 1.0));
            assert!(approx(pulse.loop_phase.expect("pulse phase") as f32, 0.0));
            assert!(approx(
                by_path(&els, "spin/#1").loop_phase.expect("spin phase") as f32,
                0.0
            ));
        }
    }
}

#[test]
fn progress_circle_supports_sizes_determinate_and_indeterminate_spin() {
    fn view(dark: &bool, _: &mut Cx<bool>) -> El {
        let k = kit(*dark);
        row()
            .gap(12.0)
            .child(
                ProgressCircle::new()
                    .key("det")
                    .value(60.0)
                    .size(Size::Md)
                    .color(Color::Accent)
                    .label("Upload")
                    .build(k),
            )
            .child(
                ProgressCircle::new()
                    .key("lg-meta")
                    .value(25.0)
                    .size(Size::Lg)
                    .label("Sync")
                    .show_label(true)
                    .show_value(true)
                    .build(k),
            )
            .child(
                ProgressCircle::new()
                    .key("ind")
                    .size(Size::Sm)
                    .is_indeterminate(true)
                    .label("Working")
                    .build(k),
            )
    }

    for dark in [false, true] {
        let mut rt = Runtime::new(dark, view, (320.0, 120.0), Env::new(dark, 1.0));
        rt.set_system_reduced_motion(false);
        rt.frame(0.0);
        let els0 = rt.elements();
        let tree = rt.accessibility_json();

        let det = by_path(&els0, "det");
        assert!(approx(det.rect[2], 28.0));
        assert!(approx(det.rect[3], 28.0));
        assert_eq!(det.role, "progressbar");
        assert_eq!(det.label.as_deref(), Some("Upload"));
        let det_a11y = find_a11y(&tree, "det").expect("det a11y");
        assert_eq!(det_a11y["role"], "progress-indicator");

        let ind = by_path(&els0, "ind");
        assert!(approx(ind.rect[2], 20.0));
        let p0 = ind.loop_phase.expect("indeterminate loop phase");
        for _ in 0..5 {
            rt.frame(0.05);
        }
        let p1 = by_path(&rt.elements(), "ind")
            .loop_phase
            .expect("indeterminate loop phase");
        assert!((p1 - p0).abs() > 0.01);

        let mut reduced = Runtime::new(dark, view, (320.0, 120.0), Env::new(dark, 1.0));
        reduced.set_system_reduced_motion(true);
        reduced.frame(0.0);
        reduced.frame(0.2);
        assert!(approx(
            by_path(&reduced.elements(), "ind")
                .loop_phase
                .expect("reduced indeterminate phase") as f32,
            0.0
        ));
    }
}

#[test]
fn table_renders_primary_tray_handles_sort_selection_and_disabled_rows() {
    use crate::core::SelectionMode;

    #[derive(Default)]
    struct State {
        sorted: Option<String>,
        selected: Option<String>,
    }

    fn view(state: &State, _: &mut Cx<State>) -> El {
        let k = kit(false);
        let mut table = Table::new()
            .key("tbl")
            .label("Team")
            .w(300.0)
            .column(TableColumn::new("Name").sortable(true))
            .column(TableColumn::new("Role").align(TableAlign::Center))
            .selection_mode(SelectionMode::Single)
            .sort(TableSort::new(
                state.sorted.as_deref().unwrap_or("name"),
                TableSortDirection::Ascending,
            ))
            .on_sort(|s: &mut State, col| s.sorted = Some(col.to_owned()))
            .on_selection_change(|s: &mut State, key| s.selected = Some(key.to_owned()))
            .row(
                TableRow::new("tony")
                    .text_value("Tony Reichert")
                    .text_cell("Tony Reichert")
                    .text_cell("CEO"),
            )
            .row(
                TableRow::new("zoey")
                    .text_value("Zoey Lang")
                    .text_cell("Zoey Lang")
                    .text_cell("Tech Lead")
                    .disabled(true),
            );
        if let Some(sel) = &state.selected {
            table = table.selected_keys([sel.as_str()]);
        }
        col().child(table.build(k))
    }

    let mut rt = Runtime::new(State::default(), view, (360.0, 220.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let els = rt.elements();
    let theme = &hero_tokens(kit(false)).theme;

    let tbl = by_path(&els, "tbl");
    assert_eq!(tbl.role, "grid");
    assert!(approx(tbl.rect[2], 300.0));
    assert!(approx_color(tbl.fill, theme.colors.surface_secondary));
    let body = by_path(&els, "tbl/body");
    assert!(approx_color(body.fill, theme.colors.surface.background));

    press_key(&mut rt, "tbl/header/col-name");
    assert_eq!(rt.state.sorted.as_deref(), Some("name"));

    press_key(&mut rt, "tbl/body/row-tony");
    assert_eq!(rt.state.selected.as_deref(), Some("tony"));

    // Disabled row ignores presses.
    press_key(&mut rt, "tbl/body/row-zoey");
    assert_eq!(rt.state.selected.as_deref(), Some("tony"));
}

#[test]
fn table_keyboard_sort_and_row_selection() {
    use crate::core::SelectionMode;

    #[derive(Default)]
    struct State {
        sorted: Option<String>,
        selected: Option<String>,
    }

    fn view(state: &State, _: &mut Cx<State>) -> El {
        let k = kit(false);
        let mut table = Table::new()
            .key("ktbl")
            .label("Team")
            .w(320.0)
            .column(TableColumn::new("Name").sortable(true))
            .column(TableColumn::new("Role"))
            .selection_mode(SelectionMode::Single)
            .on_sort(|s: &mut State, col| s.sorted = Some(col.to_owned()))
            .on_selection_change(|s: &mut State, key| s.selected = Some(key.to_owned()))
            .row(
                TableRow::new("tony")
                    .text_value("Tony Reichert")
                    .text_cell("Tony Reichert")
                    .text_cell("CEO"),
            )
            .row(
                TableRow::new("locked")
                    .text_value("Locked Row")
                    .text_cell("Locked Row")
                    .text_cell("Disabled")
                    .disabled(true),
            )
            .row(
                TableRow::new("jane")
                    .text_value("Jane Fisher")
                    .text_cell("Jane Fisher")
                    .text_cell("Designer"),
            );
        if let Some(sel) = &state.selected {
            table = table.selected_keys([sel.as_str()]);
        }
        col().child(table.build(k))
    }

    let mut rt = Runtime::new(State::default(), view, (400.0, 260.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();

    // Tab to sortable column header and activate via Enter.
    rt.key(rune::KeyEvent {
        key: rune::Key::Tab,
        mods: rune::Mods::default(),
    });
    rt.frame(0.0);
    rt.key(rune::KeyEvent {
        key: rune::Key::Enter,
        mods: rune::Mods::default(),
    });
    rt.frame(0.0);
    assert_eq!(rt.state.sorted.as_deref(), Some("name"));

    // Tab to first enabled row and select with Enter; Tab skips disabled row to jane.
    rt.key(rune::KeyEvent {
        key: rune::Key::Tab,
        mods: rune::Mods::default(),
    });
    rt.frame(0.0);
    rt.key(rune::KeyEvent {
        key: rune::Key::Enter,
        mods: rune::Mods::default(),
    });
    rt.frame(0.0);
    assert_eq!(rt.state.selected.as_deref(), Some("tony"));

    rt.key(rune::KeyEvent {
        key: rune::Key::Tab,
        mods: rune::Mods::default(),
    });
    rt.frame(0.0);
    let focused = rt
        .elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key);
    assert_eq!(focused.as_deref(), Some("row-jane"));
    rt.key(rune::KeyEvent {
        key: rune::Key::Text(" ".to_owned()),
        mods: rune::Mods::default(),
    });
    rt.frame(0.0);
    assert_eq!(rt.state.selected.as_deref(), Some("jane"));
}
