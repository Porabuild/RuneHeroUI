//! Headless `rune::{Env, Runtime}` behavior tests for `buttons` components.

use crate::core::{Color, Orientation, SelectionMode, Size, Variant};
use crate::theme::{IconName, kit};
use rune::rune_json::Value;
use rune::{Cx, El, Env, Runtime, col, el, row, text};

use super::*;

fn settle<S: 'static>(rt: &mut Runtime<S>) {
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);
}

fn click<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("missing clickable element {key:?}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
    rt.settle_all();
    rt.frame(0.0);
}

fn find_a11y<'a>(tree: &'a Value, key: &str) -> Option<&'a Value> {
    if tree.get("key").and_then(|k| k.as_str()) == Some(key) {
        return Some(tree);
    }
    tree.get("children")
        .and_then(|c| c.as_array())
        .and_then(|children| children.iter().find_map(|c| find_a11y(c, key)))
}

fn has_state(node: &Value, expected: &str) -> bool {
    node.get("states")
        .and_then(|s| s.as_array())
        .is_some_and(|arr| arr.iter().any(|item| item.as_str() == Some(expected)))
}

#[test]
fn button_press_disabled_pending_and_variants() {
    #[derive(Default)]
    struct App {
        active_presses: usize,
        tx_presses: usize,
        disabled_presses: usize,
        pending_presses: usize,
        close_presses: usize,
    }

    fn view(_: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let mut root = col().gap(8.0).padding(8.0);
        for variant in Variant::ALL {
            root = root.child(
                Button::new(variant.label())
                    .key(format!("v-{variant:?}"))
                    .variant(variant)
                    .build(k),
            );
        }
        root.child(
            Button::new("Save")
                .key("save")
                .leading_icon(IconName::Check)
                .full_width(true)
                .on_press(|s: &mut App| s.active_presses += 1)
                .on_press_tx(|s: &mut App, _tx| s.tx_presses += 1)
                .build(k),
        )
        .child(
            Button::new("Disabled")
                .key("disabled")
                .is_disabled(true)
                .on_press(|s: &mut App| s.disabled_presses += 1)
                .build(k),
        )
        .child(
            Button::new("Saving")
                .key("pending")
                .is_pending(true)
                .on_press(|s: &mut App| s.pending_presses += 1)
                .build(k),
        )
        .child(
            Button::icon_only(IconName::Plus, "Add")
                .key("icon-only")
                .size(Size::Sm)
                .build(k),
        )
        .child(
            CloseButton::new()
                .key("close")
                .on_press(|s: &mut App| s.close_presses += 1)
                .build(k),
        )
    }

    let mut rt = Runtime::new(App::default(), view, (420.0, 640.0), Env::new(false, 1.0));
    settle(&mut rt);

    let a11y = rt.accessibility_json();
    let pending = find_a11y(&a11y, "pending").expect("pending button in a11y tree");
    assert!(has_state(pending, "busy"));
    assert!(has_state(pending, "disabled"));

    let close = find_a11y(&a11y, "close").expect("close button in a11y tree");
    assert_eq!(close["role"], "button");
    assert_eq!(close["name"], "Close");

    let els = rt.elements();
    let icon_only = els
        .iter()
        .find(|e| e.key.as_deref() == Some("icon-only"))
        .expect("icon-only element");
    assert!((icon_only.rect[2] - 32.0).abs() < 0.5);
    assert!((icon_only.rect[3] - 32.0).abs() < 0.5);

    let close_el = els
        .iter()
        .find(|e| e.key.as_deref() == Some("close"))
        .expect("close element");
    assert!((close_el.rect[2] - 24.0).abs() < 0.5);
    assert!((close_el.rect[3] - 24.0).abs() < 0.5);
    assert_eq!(
        close_el.fill,
        crate::theme::Theme::light().colors.default.color
    );

    let pending_el = els
        .iter()
        .find(|e| e.key.as_deref() == Some("pending"))
        .expect("pending element");
    assert!((pending_el.layer_opacity - 1.0).abs() < 0.01);

    click(&mut rt, "save");
    click(&mut rt, "disabled");
    click(&mut rt, "pending");
    click(&mut rt, "close");

    assert_eq!(rt.state.active_presses, 1);
    assert_eq!(rt.state.tx_presses, 1);
    assert_eq!(rt.state.disabled_presses, 0);
    assert_eq!(rt.state.pending_presses, 0);
    assert_eq!(rt.state.close_presses, 1);
}

#[test]
fn button_group_joins_buttons_and_inherits_defaults() {
    #[derive(Default)]
    struct App {
        left: usize,
        right: usize,
    }

    fn view(_: &App, _: &mut Cx<App>) -> El {
        let k = kit(true);
        col().gap(12.0).padding(8.0).child(
            row()
                .gap(16.0)
                .child(
                    ButtonGroup::new()
                        .key("h-group")
                        .label("Alignment")
                        .variant(Variant::Secondary)
                        .size(Size::Sm)
                        .button(
                            Button::new("Left")
                                .key("btn-left")
                                .on_press(|s: &mut App| s.left += 1),
                        )
                        .button(Button::new("Center").key("btn-center"))
                        .button(
                            Button::new("Right")
                                .key("btn-right")
                                .variant(Variant::Primary)
                                .on_press(|s: &mut App| s.right += 1),
                        )
                        .build(k),
                )
                .child(
                    ButtonGroup::new()
                        .key("v-group")
                        .orientation(Orientation::Vertical)
                        .is_disabled(true)
                        .button(Button::new("Top").key("btn-top"))
                        .button(Button::new("Bottom").key("btn-bottom"))
                        .build(k),
                ),
        )
    }

    let mut rt = Runtime::new(App::default(), view, (420.0, 320.0), Env::new(true, 1.0));
    settle(&mut rt);

    let els = rt.elements();
    let left = els
        .iter()
        .find(|e| e.key.as_deref() == Some("btn-left"))
        .expect("btn-left");
    let center = els
        .iter()
        .find(|e| e.key.as_deref() == Some("btn-center"))
        .expect("btn-center");
    let right = els
        .iter()
        .find(|e| e.key.as_deref() == Some("btn-right"))
        .expect("btn-right");
    assert!((left.rect[3] - 32.0).abs() < 0.5);
    assert!(
        (center.rect[0] - (left.rect[0] + left.rect[2])).abs() < 0.5,
        "left/center must be flush: left={:?}, center={:?}",
        left.rect,
        center.rect
    );
    assert!(
        (right.rect[0] - (center.rect[0] + center.rect[2])).abs() < 0.5,
        "center/right must be flush: center={:?}, right={:?}",
        center.rect,
        right.rect
    );

    let h_group = els
        .iter()
        .find(|e| e.key.as_deref() == Some("h-group"))
        .expect("h-group element");
    let h_dividers: Vec<_> = els
        .iter()
        .filter(|e| e.path.starts_with(&h_group.path) && (e.rect[2] - 1.0).abs() < 0.2)
        .collect();
    assert_eq!(h_dividers.len(), 2, "expected 2 horizontal dividers");
    for divider in h_dividers {
        assert!(
            (divider.rect[3] - 16.0).abs() < 0.5,
            "horizontal ButtonGroup divider height was {}, expected 16.0",
            divider.rect[3]
        );
    }

    let a11y = rt.accessibility_json();
    let group = find_a11y(&a11y, "h-group").expect("h-group in a11y tree");
    assert_eq!(group["role"], "group");
    assert_eq!(group["name"], "Alignment");

    let top = find_a11y(&a11y, "btn-top").expect("btn-top in a11y tree");
    assert!(has_state(top, "disabled"));

    click(&mut rt, "btn-left");
    click(&mut rt, "btn-right");
    assert_eq!(rt.state.left, 1);
    assert_eq!(rt.state.right, 1);
}

#[test]
fn collapsed_outline_borders_table() {
    let w = 1.0;
    assert_eq!(
        button_group::collapsed_outline_borders(w, true, true, true),
        None
    );
    assert_eq!(
        button_group::collapsed_outline_borders(w, false, true, true),
        None
    );
    assert_eq!(
        button_group::collapsed_outline_borders(w, true, true, false),
        Some([w, 0.0, w, w])
    );
    assert_eq!(
        button_group::collapsed_outline_borders(w, true, false, true),
        Some([w, w, w, 0.0])
    );
    assert_eq!(
        button_group::collapsed_outline_borders(w, true, false, false),
        Some([w, 0.0, w, 0.0])
    );
    assert_eq!(
        button_group::collapsed_outline_borders(w, false, true, false),
        Some([w, w, 0.0, w])
    );
    assert_eq!(
        button_group::collapsed_outline_borders(w, false, false, true),
        Some([0.0, w, w, w])
    );
    assert_eq!(
        button_group::collapsed_outline_borders(w, false, false, false),
        Some([0.0, w, 0.0, w])
    );
}

#[test]
fn button_group_overlays_flush_separators_and_collapses_outline_borders() {
    struct App {
        dark: bool,
        center_clicks: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(s.dark);
        col()
            .w(420.0)
            .gap(12.0)
            .padding(8.0)
            .child(
                ButtonGroup::new()
                    .key("h-sec")
                    .variant(Variant::Secondary)
                    .size(Size::Sm)
                    .button(Button::new("Left").key("h-left"))
                    .button(
                        Button::new("Center")
                            .key("h-center")
                            .on_press(|st: &mut App| st.center_clicks += 1),
                    )
                    .button(Button::new("Right").key("h-right"))
                    .build(k),
            )
            .child(
                ButtonGroup::new()
                    .key("v-outline")
                    .variant(Variant::Outline)
                    .size(Size::Sm)
                    .orientation(Orientation::Vertical)
                    .button(Button::new("Top").key("v-top"))
                    .button(Button::new("Mid").key("v-mid"))
                    .button(Button::new("Bottom").key("v-bottom"))
                    .build(k),
            )
            .child(
                ButtonGroup::new()
                    .key("outline-lone-group")
                    .variant(Variant::Outline)
                    .size(Size::Sm)
                    .button(Button::new("Lone").key("outline-lone"))
                    .build(k),
            )
            .child(
                ButtonGroup::new()
                    .key("no-sep")
                    .variant(Variant::Secondary)
                    .size(Size::Sm)
                    .separators(false)
                    .button(Button::new("A").key("ns-a"))
                    .button(Button::new("B").key("ns-b"))
                    .build(k),
            )
            .child(
                ButtonGroup::new()
                    .key("full-w")
                    .variant(Variant::Primary)
                    .size(Size::Sm)
                    .full_width(true)
                    .button(Button::new("One").key("fw-1"))
                    .button(Button::new("Two").key("fw-2"))
                    .button(Button::new("Three").key("fw-3"))
                    .build(k),
            )
    }

    for dark in [false, true] {
        let mut rt = Runtime::new(
            App {
                dark,
                center_clicks: 0,
            },
            view,
            (480.0, 520.0),
            Env::new(dark, 1.0),
        );
        settle(&mut rt);

        let snap = rt.frame_snapshot(0.0).snapshot;
        let els = rt.elements();
        let by_key = |key: &str| {
            els.iter()
                .enumerate()
                .find(|(_, e)| e.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("missing {key} (dark={dark})"))
        };

        // Horizontal flush seams + 2 centered 50%-tall overlay dividers.
        let (_, h_group) = by_key("h-sec");
        let (_, h_left) = by_key("h-left");
        let (_, h_center) = by_key("h-center");
        let (_, h_right) = by_key("h-right");
        assert!((h_center.rect[0] - (h_left.rect[0] + h_left.rect[2])).abs() < 0.5);
        assert!((h_right.rect[0] - (h_center.rect[0] + h_center.rect[2])).abs() < 0.5);
        let h_divs: Vec<_> = els
            .iter()
            .filter(|e| e.path.starts_with(&h_group.path) && (e.rect[2] - 1.0).abs() < 0.2)
            .collect();
        assert_eq!(h_divs.len(), 2, "expected 2 horizontal dividers");
        for (div, target) in h_divs.into_iter().zip([h_center, h_right]) {
            assert!((div.rect[0] - target.rect[0]).abs() < 0.5, "{div:?}");
            assert!(
                (div.rect[1] - (target.rect[1] + 8.0)).abs() < 0.5,
                "{div:?}"
            );
            assert!((div.rect[3] - 16.0).abs() < 0.5, "{div:?}");
        }

        // Clicking directly on h-center's leading edge (under the overlay divider) activates it.
        rt.pointer_down(
            h_center.rect[0] + 0.5,
            h_center.rect[1] + h_center.rect[3] * 0.5,
        );
        rt.pointer_up(
            h_center.rect[0] + 0.5,
            h_center.rect[1] + h_center.rect[3] * 0.5,
        );
        rt.frame(0.016);
        rt.settle_all();
        assert_eq!(
            rt.state.center_clicks, 1,
            "overlay divider must not block click"
        );

        // Vertical Outline flush seams + 2 centered 50%-wide overlay dividers.
        let (_, v_group) = by_key("v-outline");
        let (v_top_idx, v_top) = by_key("v-top");
        let (v_mid_idx, v_mid) = by_key("v-mid");
        let (v_bot_idx, v_bot) = by_key("v-bottom");
        assert!((v_mid.rect[1] - (v_top.rect[1] + v_top.rect[3])).abs() < 0.5);
        assert!((v_bot.rect[1] - (v_mid.rect[1] + v_mid.rect[3])).abs() < 0.5);
        let v_divs: Vec<_> = els
            .iter()
            .filter(|e| e.path.starts_with(&v_group.path) && (e.rect[3] - 1.0).abs() < 0.2)
            .collect();
        assert_eq!(v_divs.len(), 2, "expected 2 vertical dividers");
        for (div, target) in v_divs.into_iter().zip([v_mid, v_bot]) {
            let expected_w = target.rect[2] * 0.5;
            assert!(
                div.rect[2] > 10.0 && (div.rect[2] - expected_w).abs() < 0.75,
                "vertical divider width was {}, expected ~{expected_w}",
                div.rect[2]
            );
            assert!(
                (div.rect[0] - (target.rect[0] + target.rect[2] * 0.25)).abs() < 0.75,
                "vertical divider x was {}, expected ~{}",
                div.rect[0],
                target.rect[0] + target.rect[2] * 0.25
            );
            assert!((div.rect[1] - target.rect[1]).abs() < 0.5, "{div:?}");
        }

        // Grouped Outline members emit collapsed border_sides without inset ring; lone keeps ring.
        let border_widths_for = |idx: usize| -> Option<[f32; 4]> {
            snap.commands.iter().find_map(|cmd| match cmd {
                rune::PaintCommand::Border {
                    element_index: Some(ei),
                    widths,
                    ..
                } if *ei == idx => Some(*widths),
                _ => None,
            })
        };
        assert_eq!(border_widths_for(v_top_idx), Some([1.0, 1.0, 0.0, 1.0]));
        assert_eq!(border_widths_for(v_mid_idx), Some([0.0, 1.0, 0.0, 1.0]));
        assert_eq!(border_widths_for(v_bot_idx), Some([0.0, 1.0, 1.0, 1.0]));
        assert!(v_top.border_color.is_some());
        assert!(v_mid.border_color.is_some());
        assert!(v_bot.border_color.is_some());

        let (lone_idx, lone) = by_key("outline-lone");
        assert!(lone.border_color.is_none(), "lone outline keeps inset ring");
        assert_eq!(border_widths_for(lone_idx), None);

        // separators(false) draws 0 dividers with flush seams.
        let (_, ns_group) = by_key("no-sep");
        let (_, ns_a) = by_key("ns-a");
        let (_, ns_b) = by_key("ns-b");
        assert!((ns_b.rect[0] - (ns_a.rect[0] + ns_a.rect[2])).abs() < 0.5);
        assert_eq!(
            els.iter()
                .filter(|e| e.path.starts_with(&ns_group.path) && (e.rect[2] - 1.0).abs() < 0.2)
                .count(),
            0
        );

        // full_width(true) horizontal ButtonGroup stretches all 3 members equally.
        let (_, fw_group) = by_key("full-w");
        let (_, fw1) = by_key("fw-1");
        let (_, fw2) = by_key("fw-2");
        let (_, fw3) = by_key("fw-3");
        let expected_each = fw_group.rect[2] / 3.0;
        for member in [fw1, fw2, fw3] {
            assert!(
                (member.rect[2] - expected_each).abs() < 1.5,
                "full_width member {:?} width was {}, expected ~{expected_each} (group={:?}, fw1={:?}, fw2={:?}, fw3={:?})",
                member.key,
                member.rect[2],
                fw_group.rect,
                fw1.rect,
                fw2.rect,
                fw3.rect
            );
        }
        assert!((fw2.rect[0] - (fw1.rect[0] + fw1.rect[2])).abs() < 0.5);
        assert!((fw3.rect[0] - (fw2.rect[0] + fw2.rect[2])).abs() < 0.5);
    }
}

#[test]
fn toggle_button_toggles_state_and_exposes_pressed_aria() {
    #[derive(Default)]
    struct App {
        bold: bool,
        disabled_toggled: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        row()
            .gap(8.0)
            .padding(8.0)
            .child(
                ToggleButton::new("Bold")
                    .key("bold")
                    .is_selected(s.bold)
                    .on_toggle(|s: &mut App, selected| s.bold = selected)
                    .build(k),
            )
            .child(
                ToggleButton::new("Italic")
                    .key("italic")
                    .variant(ToggleVariant::Ghost)
                    .is_selected(false)
                    .is_disabled(true)
                    .on_toggle(|s: &mut App, _| s.disabled_toggled = true)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(App::default(), view, (320.0, 120.0), Env::new(false, 1.0));
    settle(&mut rt);

    let before = rt.accessibility_json();
    let bold_before = find_a11y(&before, "bold").expect("bold toggle");
    assert_eq!(bold_before["role"], "button");
    assert!(has_state(bold_before, "unchecked"));

    click(&mut rt, "bold");
    click(&mut rt, "italic");
    assert!(rt.state.bold);
    assert!(!rt.state.disabled_toggled);

    let after = rt.accessibility_json();
    let bold_after = find_a11y(&after, "bold").expect("bold toggle after");
    assert!(has_state(bold_after, "checked"));

    let k = kit(false);
    let tokens = crate::components::common::hero_tokens(k);
    let expected_bg = crate::components::common::soft_bg_for_role(&tokens.theme, Color::Accent);
    let bold_el = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("bold"))
        .expect("bold element");
    assert_eq!(bold_el.fill, expected_bg);
    assert_ne!(bold_el.fill, tokens.theme.colors.accent.color);
}

#[test]
fn tabs_switch_selection_and_skip_disabled() {
    struct App {
        selected: String,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .gap(12.0)
            .padding(8.0)
            .child(
                Tabs::new("nav")
                    .label("Sections")
                    .variant(TabsVariant::Primary)
                    .selected(s.selected.clone())
                    .tab(TabItem::new("overview", "Overview").panel(text("Overview body")))
                    .tab(TabItem::new("billing", "Billing").panel(text("Billing body")))
                    .tab(
                        TabItem::new("locked", "Locked")
                            .is_disabled(true)
                            .panel(text("Locked body")),
                    )
                    .on_select(|s: &mut App, id| s.selected = id.to_owned())
                    .build(k),
            )
            .child(
                Tabs::new("secondary")
                    .variant(TabsVariant::Secondary)
                    .tab(TabItem::new("a", "A"))
                    .tab(TabItem::new("b", "B"))
                    .build(k),
            )
    }

    let mut rt = Runtime::new(
        App {
            selected: "overview".to_owned(),
        },
        view,
        (480.0, 240.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    let a11y = rt.accessibility_json();
    let overview = find_a11y(&a11y, "nav-tab-overview").expect("overview tab");
    assert_eq!(overview["role"], "tab");
    assert!(has_state(overview, "selected"));

    click(&mut rt, "nav-tab-billing");
    assert_eq!(rt.state.selected, "billing");

    click(&mut rt, "nav-tab-locked");
    assert_eq!(rt.state.selected, "billing");

    let els = rt.elements();
    let primary_list = els
        .iter()
        .find(|e| e.key.as_deref() == Some("nav/tablist"))
        .expect("nav/tablist element");
    let secondary_list = els
        .iter()
        .find(|e| e.key.as_deref() == Some("secondary/tablist"))
        .expect("secondary/tablist element");
    assert!(
        primary_list.rect[2] < 400.0,
        "Primary tablist should shrink-wrap, got {}",
        primary_list.rect[2]
    );
    assert!(
        secondary_list.rect[2] > 450.0,
        "Secondary tablist baseline should span container width, got {}",
        secondary_list.rect[2]
    );

    let a11y_after = rt.accessibility_json();
    let billing = find_a11y(&a11y_after, "nav-tab-billing").expect("billing tab");
    assert!(has_state(billing, "selected"));
}

#[test]
fn accordion_and_disclosure_expand_and_collapse() {
    #[derive(Default)]
    struct App {
        open_items: Vec<String>,
        disclosure_open: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .gap(12.0)
            .padding(8.0)
            .w(360.0)
            .child(
                Accordion::new("faq")
                    .variant(AccordionVariant::Surface)
                    .multiple(true)
                    .expanded_keys(s.open_items.iter().cloned())
                    .item(AccordionItem::new("one", "First").content(text("Answer one")))
                    .item(AccordionItem::new("two", "Second").content(text("Answer two")))
                    .on_toggle(|s: &mut App, id| {
                        if let Some(pos) = s.open_items.iter().position(|item| item == id) {
                            s.open_items.remove(pos);
                        } else {
                            s.open_items.push(id.to_owned());
                        }
                    })
                    .build(k),
            )
            .child(
                Disclosure::new("details", "More details")
                    .is_expanded(s.disclosure_open)
                    .content(text("Hidden body text"))
                    .on_toggle(|s: &mut App| s.disclosure_open = !s.disclosure_open)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(App::default(), view, (420.0, 480.0), Env::new(false, 1.0));
    settle(&mut rt);

    let a11y = rt.accessibility_json();
    assert!(has_state(
        find_a11y(&a11y, "faq/item-one/trigger").expect("faq trigger 1"),
        "collapsed"
    ));
    assert!(has_state(
        find_a11y(&a11y, "details/trigger").expect("disclosure trigger"),
        "collapsed"
    ));

    click(&mut rt, "faq/item-one/trigger");
    click(&mut rt, "faq/item-two/trigger");
    click(&mut rt, "details/trigger");
    assert_eq!(rt.state.open_items, vec!["one", "two"]);
    assert!(rt.state.disclosure_open);

    let after = rt.accessibility_json();
    assert!(has_state(
        find_a11y(&after, "faq/item-one/trigger").expect("faq trigger 1 open"),
        "expanded"
    ));
    assert!(has_state(
        find_a11y(&after, "faq/item-two/trigger").expect("faq trigger 2 open"),
        "expanded"
    ));
    assert!(has_state(
        find_a11y(&after, "details/trigger").expect("disclosure trigger open"),
        "expanded"
    ));

    let els = rt.elements();
    let faq_trigger = els
        .iter()
        .find(|e| e.key.as_deref() == Some("faq/item-one/trigger"))
        .expect("faq trigger 1 element");
    assert!((faq_trigger.inset[1] - 16.0).abs() < 0.5);
    assert!((faq_trigger.inset[3] - 16.0).abs() < 0.5);
    let disc_trigger = els
        .iter()
        .find(|e| e.key.as_deref() == Some("details/trigger"))
        .expect("disclosure trigger element");
    assert!(
        disc_trigger.rect[2] < 240.0,
        "standalone Disclosure trigger should hug content, got {}",
        disc_trigger.rect[2]
    );

    click(&mut rt, "details/trigger");
    assert!(!rt.state.disclosure_open);
}

#[test]
fn pagination_changes_pages_and_respects_bounds() {
    struct App {
        page: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(8.0).child(
            Pagination::new("pager", s.page, 10)
                .summary(format!("Page {} of 10", s.page))
                .on_change(|s: &mut App, page| s.page = page)
                .build(k),
        )
    }

    let mut rt = Runtime::new(App { page: 1 }, view, (520.0, 120.0), Env::new(false, 1.0));
    settle(&mut rt);

    let page1_el = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("pager/page-1"))
        .expect("page 1 element");
    let light = crate::theme::Theme::light();
    assert_eq!(page1_el.fill, light.colors.default.color);
    assert_ne!(page1_el.fill, light.colors.accent.color);

    let a11y = rt.accessibility_json();
    let prev = find_a11y(&a11y, "pager/prev").expect("prev button");
    assert!(has_state(prev, "disabled"));
    let page1 = find_a11y(&a11y, "pager/page-1").expect("page 1");
    assert_eq!(page1["current"], "page");

    click(&mut rt, "pager/prev");
    assert_eq!(rt.state.page, 1);

    click(&mut rt, "pager/next");
    assert_eq!(rt.state.page, 2);

    click(&mut rt, "pager/page-10");
    assert_eq!(rt.state.page, 10);

    let end_a11y = rt.accessibility_json();
    assert!(has_state(
        find_a11y(&end_a11y, "pager/next").expect("next button at end"),
        "disabled"
    ));
    assert_eq!(
        find_a11y(&end_a11y, "pager/page-10").expect("page 10")["current"],
        "page"
    );
}

#[test]
fn tag_group_selects_and_removes_tags() {
    struct App {
        tags: Vec<&'static str>,
        selected: Vec<String>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let mut group = TagGroup::new("skills")
            .label("Skills")
            .selection_mode(SelectionMode::Multiple)
            .color(Color::Accent)
            .selected(s.selected.iter().cloned())
            .on_select(|s: &mut App, id| {
                if let Some(pos) = s.selected.iter().position(|k| k == id) {
                    s.selected.remove(pos);
                } else {
                    s.selected.push(id.to_owned());
                }
            })
            .on_remove(|s: &mut App, id| {
                s.tags.retain(|t| *t != id);
                s.selected.retain(|k| k != id);
            });
        for tag in &s.tags {
            group = group.tag(TagItem::new(*tag, *tag));
        }
        col().padding(8.0).child(group.build(k))
    }

    let mut rt = Runtime::new(
        App {
            tags: vec!["Rust", "Rune", "UI"],
            selected: Vec::new(),
        },
        view,
        (420.0, 120.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    let rust_pill = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("skills/tag-Rust"))
        .expect("rust tag pill");
    assert!(
        (rust_pill.rect[3] - 24.0).abs() < 0.5,
        "TagGroup Md height should be 24pt, got {}",
        rust_pill.rect[3]
    );

    click(&mut rt, "skills/tag-Rust/select");
    assert_eq!(rt.state.selected, vec!["Rust"]);

    let a11y = rt.accessibility_json();
    assert!(has_state(
        find_a11y(&a11y, "skills/tag-Rust/select").expect("rust select"),
        "checked"
    ));

    click(&mut rt, "skills/tag-Rune/remove");
    assert_eq!(rt.state.tags, vec!["Rust", "UI"]);
}

#[test]
fn chip_dismiss_badge_anchor_kbd_breadcrumbs_and_link() {
    #[derive(Default)]
    struct App {
        dismissed: usize,
        crumb: Option<String>,
        link_presses: usize,
    }

    fn view(_: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .items_start()
            .gap(12.0)
            .padding(16.0)
            .child(
                Chip::new("Beta")
                    .key("chip")
                    .variant(ChipVariant::Soft)
                    .color(Color::Success)
                    .leading_icon(IconName::Check)
                    .on_dismiss(|s: &mut App| s.dismissed += 1)
                    .build(k),
            )
            .child(
                BadgeAnchor::new(el().key("avatar-box").size(40.0, 40.0).radius(20.0))
                    .key("badge-anchor")
                    .badge(
                        Badge::count(120)
                            .key("badge-count")
                            .max(99)
                            .color(Color::Danger)
                            .placement(BadgePlacement::TopRight),
                    )
                    .badge(
                        Badge::dot()
                            .key("badge-dot")
                            .color(Color::Success)
                            .placement(BadgePlacement::BottomRight),
                    )
                    .build(k),
            )
            .child(
                Kbd::new()
                    .key("kbd")
                    .abbr(KbdKey::Command)
                    .text("K")
                    .build(k),
            )
            .child(
                Breadcrumbs::new("crumbs")
                    .item(BreadcrumbItem::new("home", "Home"))
                    .item(BreadcrumbItem::new("docs", "Docs"))
                    .item(BreadcrumbItem::new("buttons", "Buttons"))
                    .on_select(|s: &mut App, id| s.crumb = Some(id.to_owned()))
                    .build(k),
            )
            .child(
                Link::new("Documentation")
                    .key("docs-link")
                    .href("https://example.com/docs")
                    .underline(LinkUnderline::Always)
                    .is_external(true)
                    .on_press(|s: &mut App| s.link_presses += 1)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(App::default(), view, (420.0, 320.0), Env::new(false, 1.0));
    settle(&mut rt);

    click(&mut rt, "chip/dismiss");
    assert_eq!(rt.state.dismissed, 1);

    let els = rt.elements();
    let avatar = els
        .iter()
        .find(|e| e.key.as_deref() == Some("avatar-box"))
        .expect("avatar-box");
    let count_badge = els
        .iter()
        .find(|e| e.key.as_deref() == Some("badge-count"))
        .expect("badge-count");
    assert!(count_badge.rect[0] + count_badge.rect[2] > avatar.rect[0] + avatar.rect[2] - 0.5);
    assert!(count_badge.rect[1] < avatar.rect[1]);

    let dot_badge = els
        .iter()
        .find(|e| e.key.as_deref() == Some("badge-dot"))
        .expect("badge-dot");
    assert!(dot_badge.rect[1] + dot_badge.rect[3] > avatar.rect[1] + avatar.rect[3] - 0.5);

    let count_pose = rt.presented_pose("badge-count").expect("badge-count pose");
    let count_shadows = count_pose.shadows();
    assert_eq!(count_shadows.len(), 1);
    assert_eq!(
        count_shadows[0].color,
        crate::theme::Theme::light().colors.surface.background
    );

    let a11y = rt.accessibility_json();
    let kbd = find_a11y(&a11y, "kbd").expect("kbd in a11y tree");
    assert_eq!(kbd["role"], "group");
    assert_eq!(kbd["name"], "Command K");

    let current = find_a11y(&a11y, "crumbs/item-buttons").expect("current breadcrumb");
    assert_eq!(current["current"], "page");

    let link = find_a11y(&a11y, "docs-link").expect("docs-link in a11y tree");
    assert_eq!(link["role"], "link");
    assert_eq!(link["name"], "Documentation");

    click(&mut rt, "crumbs/item-docs");
    assert_eq!(rt.state.crumb.as_deref(), Some("docs"));

    click(&mut rt, "docs-link");
    assert_eq!(rt.state.link_presses, 1);
}

fn click_no_settle<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("missing clickable element {key:?}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

#[test]
fn tabs_indicator_slides_smoothly_and_disclosure_animates_mid_flight() {
    struct App {
        primary: String,
        secondary: String,
        open: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .gap(16.0)
            .padding(8.0)
            .w(420.0)
            .child(
                Tabs::new("p")
                    .variant(TabsVariant::Primary)
                    .selected(s.primary.clone())
                    .tab(TabItem::new("a", "Overview"))
                    .tab(TabItem::new("b", "Metrics"))
                    .tab(TabItem::new("c", "Settings"))
                    .on_select(|s: &mut App, id| s.primary = id.to_owned())
                    .build(k),
            )
            .child(
                Tabs::new("s")
                    .variant(TabsVariant::Secondary)
                    .selected(s.secondary.clone())
                    .tab(TabItem::new("x", "Tokens"))
                    .tab(TabItem::new("y", "Layout"))
                    .on_select(|s: &mut App, id| s.secondary = id.to_owned())
                    .build(k),
            )
            .child(
                Disclosure::new("disc", "Runtime notes")
                    .is_expanded(s.open)
                    .content(text("Body line 1\nBody line 2\nBody line 3"))
                    .on_toggle(|s: &mut App| s.open = !s.open)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(
        App {
            primary: "a".to_owned(),
            secondary: "x".to_owned(),
            open: false,
        },
        view,
        (460.0, 320.0),
        Env::new(false, 1.0),
    );
    // Extra frame so memo::layout_with resolves and mounts both sliding indicators.
    settle(&mut rt);
    settle(&mut rt);

    let (p_start, _) = rt.presented("p-indicator").expect("primary indicator");
    let (p_list, _) = rt.presented("p/tablist").expect("primary tablist");
    let (p_tab_a, _) = rt.presented("p-tab-a").expect("primary tab a");
    let p_tab_a_info = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("p-tab-a"))
        .expect("p-tab-a info");
    assert!((p_tab_a_info.inset[0] - 16.0).abs() < 0.5);
    assert!((p_tab_a_info.inset[2] - 16.0).abs() < 0.5);
    for i in 0..4 {
        assert!(
            (p_start[i] - p_tab_a[i]).abs() < 0.5,
            "Primary start indicator[{i}]={} != tab-a[{i}]={}",
            p_start[i],
            p_tab_a[i]
        );
    }
    assert!(
        (p_start[0] - p_list[0] - 4.0).abs() < 0.5,
        "Primary pill left inset should be 4pt: pill_x={}, list_x={}",
        p_start[0],
        p_list[0]
    );
    assert!(
        (p_start[1] - p_list[1] - 4.0).abs() < 0.5,
        "Primary pill top inset should be 4pt: pill_y={}, list_y={}",
        p_start[1],
        p_list[1]
    );
    assert!(
        (p_list[3] - (p_start[1] - p_list[1] + p_start[3]) - 4.0).abs() < 0.5,
        "Primary pill bottom inset should be 4pt: list_h={}, pill_y_rel={}, pill_h={}",
        p_list[3],
        p_start[1] - p_list[1],
        p_start[3]
    );
    let (s_start, _) = rt.presented("s-indicator").expect("secondary indicator");
    let (s_tab_x, _) = rt.presented("s-tab-x").expect("secondary tab x");
    assert!(
        (s_start[0] - s_tab_x[0]).abs() < 0.5,
        "Secondary start x={} != tab-x x={}",
        s_start[0],
        s_tab_x[0]
    );
    assert!(
        (s_start[2] - s_tab_x[2]).abs() < 0.5,
        "Secondary start w={} != tab-x w={}",
        s_start[2],
        s_tab_x[2]
    );
    assert!(
        ((s_start[1] + s_start[3]) - (s_tab_x[1] + s_tab_x[3])).abs() < 1.0,
        "Secondary start bottom={} != tab-x bottom={}",
        s_start[1] + s_start[3],
        s_tab_x[1] + s_tab_x[3]
    );
    let (disc_closed, _) = rt
        .presented("disc/content")
        .expect("closed disclosure body");
    assert!(disc_closed[3] < 0.5);

    click_no_settle(&mut rt, "p-tab-c");
    rt.frame(0.03);
    let (p_mid, _) = rt
        .presented("p-indicator")
        .expect("primary indicator mid-flight");
    settle(&mut rt);
    let (p_end, _) = rt
        .presented("p-indicator")
        .expect("primary indicator settled");
    let (p_tab_c, _) = rt.presented("p-tab-c").expect("primary tab c");
    for i in 0..4 {
        assert!(
            (p_end[i] - p_tab_c[i]).abs() < 0.5,
            "Primary end indicator[{i}]={} != tab-c[{i}]={}",
            p_end[i],
            p_tab_c[i]
        );
    }
    assert!(
        p_start[0] < p_mid[0] && p_mid[0] < p_end[0],
        "expected Primary indicator x to slide: start={}, mid={}, end={}",
        p_start[0],
        p_mid[0],
        p_end[0]
    );

    click_no_settle(&mut rt, "s-tab-y");
    rt.frame(0.03);
    let (s_mid, _) = rt
        .presented("s-indicator")
        .expect("secondary indicator mid-flight");
    settle(&mut rt);
    let (s_end, _) = rt
        .presented("s-indicator")
        .expect("secondary indicator settled");
    let (s_tab_y, _) = rt.presented("s-tab-y").expect("secondary tab y");
    assert!(
        (s_end[0] - s_tab_y[0]).abs() < 0.5,
        "Secondary end x={} != tab-y x={}",
        s_end[0],
        s_tab_y[0]
    );
    assert!(
        (s_end[2] - s_tab_y[2]).abs() < 0.5,
        "Secondary end w={} != tab-y w={}",
        s_end[2],
        s_tab_y[2]
    );
    assert!(
        ((s_end[1] + s_end[3]) - (s_tab_y[1] + s_tab_y[3])).abs() < 1.0,
        "Secondary end bottom={} != tab-y bottom={}",
        s_end[1] + s_end[3],
        s_tab_y[1] + s_tab_y[3]
    );
    assert!(
        s_start[0] < s_mid[0] && s_mid[0] < s_end[0],
        "expected Secondary indicator x to slide: start={}, mid={}, end={}",
        s_start[0],
        s_mid[0],
        s_end[0]
    );

    click_no_settle(&mut rt, "disc/trigger");
    rt.frame(0.04);
    let (disc_mid, _) = rt
        .presented("disc/content")
        .expect("disclosure body mid-flight");
    settle(&mut rt);
    let (disc_open, _) = rt
        .presented("disc/content")
        .expect("disclosure body settled");
    assert!(
        disc_mid[3] > 0.5 && disc_mid[3] < disc_open[3],
        "expected Disclosure height to animate: mid={}, open={}",
        disc_mid[3],
        disc_open[3]
    );
}

#[test]
fn button_press_scale_applies_only_to_standalone_enabled_buttons() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(false);
        col()
            .items_start()
            .gap(8.0)
            .padding(8.0)
            .child(
                Button::new("Pressed")
                    .key("btn-pressed")
                    .state(rune_kit::State::Pressed)
                    .build(k),
            )
            .child(
                Button::new("Disabled")
                    .key("btn-disabled")
                    .state(rune_kit::State::Pressed)
                    .is_disabled(true)
                    .build(k),
            )
            .child(
                Button::new("Pending")
                    .key("btn-pending")
                    .state(rune_kit::State::Pressed)
                    .is_pending(true)
                    .build(k),
            )
            .child(
                ButtonGroup::new()
                    .key("grp")
                    .button(
                        Button::new("Member")
                            .key("btn-group-member")
                            .state(rune_kit::State::Pressed),
                    )
                    .build(k),
            )
            .child(
                CloseButton::new()
                    .key("close-pressed")
                    .state(rune_kit::State::Pressed)
                    .build(k),
            )
            .child(
                ToggleButton::new("Toggle")
                    .key("toggle-pressed")
                    .state(rune_kit::State::Pressed)
                    .build(k),
            )
            .child(
                BadgeAnchor::new(el().size(32.0, 32.0))
                    .cutout_color(crate::theme::Theme::light().colors.background)
                    .badge(Badge::dot().key("custom-cutout-dot"))
                    .build(k),
            )
    }

    let mut rt = Runtime::new((), view, (320.0, 320.0), Env::new(false, 1.0));
    settle(&mut rt);

    let els = rt.elements();
    let find_scale = |key: &str| {
        els.iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("missing {key}"))
            .scale
    };
    assert!(find_scale("btn-pressed") < 0.99);
    assert!(find_scale("close-pressed") < 0.99);
    assert!(find_scale("toggle-pressed") < 0.99);
    assert!((find_scale("btn-disabled") - 1.0).abs() < 0.001);
    assert!((find_scale("btn-pending") - 1.0).abs() < 0.001);
    assert!((find_scale("btn-group-member") - 1.0).abs() < 0.001);

    let custom_pose = rt
        .presented_pose("custom-cutout-dot")
        .expect("custom-cutout-dot pose");
    assert_eq!(
        custom_pose.shadows()[0].color,
        crate::theme::Theme::light().colors.background
    );
}

#[test]
fn toolbar_roving_focus_attached_surface_and_separator() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(true);
        col().items_start().gap(12.0).padding(8.0).child(
            Toolbar::new()
                .key("tb")
                .label("Edit actions")
                .is_attached(true)
                .child(
                    Button::new("Cut")
                        .key("tb-cut")
                        .variant(Variant::Tertiary)
                        .size(Size::Sm)
                        .build(k),
                )
                .separator()
                .child(
                    Button::new("Copy")
                        .key("tb-copy")
                        .variant(Variant::Tertiary)
                        .size(Size::Sm)
                        .build(k),
                )
                .child(
                    Button::new("Paste")
                        .key("tb-paste")
                        .variant(Variant::Tertiary)
                        .size(Size::Sm)
                        .build(k),
                )
                .build(k),
        )
    }

    let mut rt = Runtime::new((), view, (420.0, 120.0), Env::new(true, 1.0));
    settle(&mut rt);

    let a11y = rt.accessibility_json();
    let tb = find_a11y(&a11y, "tb").expect("toolbar in a11y tree");
    assert_eq!(tb["role"], "toolbar");
    assert_eq!(tb["name"], "Edit actions");

    let els = rt.elements();
    let tb_el = els
        .iter()
        .find(|e| e.key.as_deref() == Some("tb"))
        .expect("tb element");
    assert_eq!(
        tb_el.fill,
        crate::theme::Theme::dark().colors.surface.background
    );
    assert!(tb_el.border_color.is_some());

    let sep = els
        .iter()
        .find(|e| e.path.starts_with(&tb_el.path) && e.role == "separator")
        .expect("toolbar separator");
    assert!((sep.rect[2] - 1.0).abs() < 0.2);
    assert!((sep.rect[3] - 16.0).abs() < 0.5);

    // Move focus into the toolbar via Tab and rove with arrow keys without wrapping.
    let key = |rt: &mut Runtime<()>, k: rune::Key| {
        rt.key(rune::KeyEvent {
            key: k,
            mods: rune::Mods::default(),
        });
        rt.frame(0.016);
    };
    let focused_key = |rt: &Runtime<()>| {
        rt.elements()
            .into_iter()
            .find(|e| e.focused)
            .and_then(|e| e.key)
    };
    key(&mut rt, rune::Key::Tab);
    assert_eq!(focused_key(&rt).as_deref(), Some("tb-cut"));
    key(&mut rt, rune::Key::Right);
    assert_eq!(focused_key(&rt).as_deref(), Some("tb-copy"));
    key(&mut rt, rune::Key::Right);
    assert_eq!(focused_key(&rt).as_deref(), Some("tb-paste"));
    key(&mut rt, rune::Key::Right);
    assert_eq!(focused_key(&rt).as_deref(), Some("tb-paste"));
    key(&mut rt, rune::Key::Left);
    assert_eq!(focused_key(&rt).as_deref(), Some("tb-copy"));
}

#[test]
fn tabs_vertical_secondary_indicator_matches_selected_tab_geometry() {
    struct App {
        selected: String,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().w(260.0).padding(8.0).child(
            Tabs::new("vt")
                .variant(TabsVariant::Secondary)
                .orientation(Orientation::Vertical)
                .selected(s.selected.clone())
                .tab(TabItem::new("one", "General"))
                .tab(TabItem::new("two", "Security"))
                .on_select(|s: &mut App, id| s.selected = id.to_owned())
                .build(k),
        )
    }

    let mut rt = Runtime::new(
        App {
            selected: "one".to_owned(),
        },
        view,
        (300.0, 200.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);
    settle(&mut rt);

    let (ind_one, _) = rt.presented("vt-indicator").expect("vertical indicator 1");
    let (tab_one, _) = rt.presented("vt-tab-one").expect("vertical tab one");
    assert!((ind_one[1] - tab_one[1]).abs() < 0.5);
    assert!((ind_one[3] - tab_one[3]).abs() < 0.5);
    assert!(((ind_one[0] + ind_one[2]) - (tab_one[0] + tab_one[2])).abs() < 1.0);

    click_no_settle(&mut rt, "vt-tab-two");
    settle(&mut rt);
    let (ind_two, _) = rt.presented("vt-indicator").expect("vertical indicator 2");
    let (tab_two, _) = rt.presented("vt-tab-two").expect("vertical tab two");
    assert!((ind_two[1] - tab_two[1]).abs() < 0.5);
    assert!((ind_two[3] - tab_two[3]).abs() < 0.5);
    assert!(((ind_two[0] + ind_two[2]) - (tab_two[0] + tab_two[2])).abs() < 1.0);
}

#[test]
fn tabs_keyboard_roving_automatic_manual_and_vertical() {
    use rune::{Key, KeyEvent, Mods};
    use rune_headless::TabActivation;

    struct App {
        selected: String,
    }

    fn key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
        rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        settle(rt);
    }

    fn focused_key<S: 'static>(rt: &Runtime<S>) -> Option<String> {
        rt.elements()
            .into_iter()
            .find(|e| e.focused)
            .and_then(|e| e.key)
    }

    // 1. Horizontal Automatic activation skips disabled middle tab and supports Home/End.
    fn auto_view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().w(400.0).padding(8.0).child(
            Tabs::new("auto")
                .activation(TabActivation::Automatic)
                .selected(s.selected.clone())
                .tab(TabItem::new("one", "One"))
                .tab(TabItem::new("mid", "Middle").is_disabled(true))
                .tab(TabItem::new("three", "Three"))
                .on_select(|s: &mut App, id| s.selected = id.to_owned())
                .build(k),
        )
    }

    let mut auto_rt = Runtime::new(
        App {
            selected: "one".to_owned(),
        },
        auto_view,
        (420.0, 120.0),
        Env::new(false, 1.0),
    );
    settle(&mut auto_rt);
    key(&mut auto_rt, Key::Tab);
    assert_eq!(focused_key(&auto_rt).as_deref(), Some("auto-tab-one"));
    key(&mut auto_rt, Key::Right);
    assert_eq!(focused_key(&auto_rt).as_deref(), Some("auto-tab-three"));
    assert_eq!(auto_rt.state.selected, "three");
    key(&mut auto_rt, Key::Left);
    assert_eq!(focused_key(&auto_rt).as_deref(), Some("auto-tab-one"));
    assert_eq!(auto_rt.state.selected, "one");
    key(&mut auto_rt, Key::End);
    assert_eq!(focused_key(&auto_rt).as_deref(), Some("auto-tab-three"));
    assert_eq!(auto_rt.state.selected, "three");
    key(&mut auto_rt, Key::Home);
    assert_eq!(focused_key(&auto_rt).as_deref(), Some("auto-tab-one"));
    assert_eq!(auto_rt.state.selected, "one");

    // 2. Horizontal Manual activation moves focus without selecting until Enter.
    fn manual_view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().w(400.0).padding(8.0).child(
            Tabs::new("man")
                .activation(TabActivation::Manual)
                .selected(s.selected.clone())
                .tab(TabItem::new("one", "One"))
                .tab(TabItem::new("mid", "Middle").is_disabled(true))
                .tab(TabItem::new("three", "Three"))
                .on_select(|s: &mut App, id| s.selected = id.to_owned())
                .build(k),
        )
    }

    let mut man_rt = Runtime::new(
        App {
            selected: "one".to_owned(),
        },
        manual_view,
        (420.0, 120.0),
        Env::new(false, 1.0),
    );
    settle(&mut man_rt);
    key(&mut man_rt, Key::Tab);
    assert_eq!(focused_key(&man_rt).as_deref(), Some("man-tab-one"));
    key(&mut man_rt, Key::Right);
    assert_eq!(focused_key(&man_rt).as_deref(), Some("man-tab-three"));
    assert_eq!(
        man_rt.state.selected, "one",
        "Manual activation must not select on arrow focus move"
    );
    key(&mut man_rt, Key::Enter);
    assert_eq!(man_rt.state.selected, "three");

    // 3. Vertical Automatic roves on Up/Down and ignores Left/Right.
    fn vertical_view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().w(240.0).padding(8.0).child(
            Tabs::new("vert")
                .orientation(Orientation::Vertical)
                .activation(TabActivation::Automatic)
                .selected(s.selected.clone())
                .tab(TabItem::new("one", "General"))
                .tab(TabItem::new("two", "Security"))
                .on_select(|s: &mut App, id| s.selected = id.to_owned())
                .build(k),
        )
    }

    let mut vert_rt = Runtime::new(
        App {
            selected: "one".to_owned(),
        },
        vertical_view,
        (280.0, 200.0),
        Env::new(false, 1.0),
    );
    settle(&mut vert_rt);
    key(&mut vert_rt, Key::Tab);
    assert_eq!(focused_key(&vert_rt).as_deref(), Some("vert-tab-one"));
    key(&mut vert_rt, Key::Right);
    assert_eq!(vert_rt.state.selected, "one");
    key(&mut vert_rt, Key::Left);
    assert_eq!(vert_rt.state.selected, "one");
    key(&mut vert_rt, Key::Down);
    assert_eq!(focused_key(&vert_rt).as_deref(), Some("vert-tab-two"));
    assert_eq!(vert_rt.state.selected, "two");
    key(&mut vert_rt, Key::Up);
    assert_eq!(focused_key(&vert_rt).as_deref(), Some("vert-tab-one"));
    assert_eq!(vert_rt.state.selected, "one");
}
