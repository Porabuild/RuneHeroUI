//! Headless runtime behavior tests for all HeroUI v3 overlay components.

use crate::core::{Backdrop, Color, FieldVariant, Filter, Placement, Sensitivity, Size};
use crate::theme::{IconName, Theme, kit};
use rune::{El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col, el, text};
use rune_kit::root;

use super::*;

fn settle<S: 'static>(rt: &mut Runtime<S>) {
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
}

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<rune::ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
}

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("element `{key}` not found"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn press_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

#[test]
fn modal_open_close_backdrop_and_escape() {
    struct App {
        open: bool,
        dismissible: bool,
        backdrop: Backdrop,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let trigger = Modal::new("m")
            .open(s.open)
            .size(ModalSize::Sm)
            .backdrop(s.backdrop)
            .dismissible(s.dismissible)
            .title("Edit profile")
            .description("Update your display details.")
            .child(text("Modal body copy"))
            .trigger(el().key("open-btn").size(80.0, 32.0))
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .build(k, &mut layer);
        root(col().w_full().h_full().child(trigger), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: true,
            dismissible: true,
            backdrop: Backdrop::Blur,
            closes: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    let dialog = find_el(&rt, "m-dialog").expect("modal dialog");
    assert_eq!(dialog.role, "dialog");
    assert!(dialog.target[2] <= 384.5);
    assert!(find_el(&rt, "m-scrim").is_some());
    let close_el = find_el(&rt, "close").expect("close pill");
    assert_eq!(close_el.fill, Theme::light().colors.default.color);
    assert!((close_el.target[2] - 24.0).abs() < 0.5);
    assert!((close_el.target[3] - 24.0).abs() < 0.5);
    let light_default = Theme::light().colors.default;
    assert_ne!(
        crate::core::mix_oklab(light_default.color, light_default.foreground, 0.10),
        light_default.hover(),
        "close_button_el pressed tone must differ from hover"
    );

    // Close button dismisses.
    click_key(&mut rt, "close");
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);
    assert!(find_el(&rt, "m-dialog").is_none());

    // Outside click on scrim dismisses.
    rt.update(|s, _| {
        s.open = true;
        s.backdrop = Backdrop::Opaque;
    });
    settle(&mut rt);
    rt.pointer_down(10.0, 10.0);
    rt.pointer_up(10.0, 10.0);
    settle(&mut rt);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 2);

    // Escape dismisses.
    rt.update(|s, _| {
        s.open = true;
        s.backdrop = Backdrop::Transparent;
    });
    settle(&mut rt);
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 3);

    // Non-dismissible blocks scrim click and Escape.
    rt.update(|s, _| {
        s.open = true;
        s.dismissible = false;
    });
    settle(&mut rt);
    rt.pointer_down(10.0, 10.0);
    rt.pointer_up(10.0, 10.0);
    settle(&mut rt);
    press_key(&mut rt, Key::Escape);
    assert!(rt.state.open);
    assert_eq!(rt.state.closes, 3);

    for sz in ModalSize::ALL {
        assert!(!sz.label().is_empty());
    }
    assert_eq!(ModalSize::Full.max_width(), None);
}

#[test]
fn alert_dialog_confirm_cancel_and_outside_block() {
    struct App {
        open: bool,
        confirmed: usize,
        cancelled: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        AlertDialog::new("del")
            .open(s.open)
            .color(Color::Danger)
            .title("Delete item?")
            .description("This cannot be undone.")
            .cancel_label("Keep")
            .confirm_label("Delete")
            .on_cancel(|a: &mut App| {
                a.open = false;
                a.cancelled += 1;
            })
            .on_confirm(|a: &mut App| {
                a.open = false;
                a.confirmed += 1;
            })
            .build(k, &mut layer);
        root(col().w_full().h_full(), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: true,
            confirmed: 0,
            cancelled: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    let dialog = find_el(&rt, "del-dialog").expect("alert dialog");
    assert_eq!(dialog.role, "alertdialog");
    assert!(find_el(&rt, "status-icon").is_some());
    assert!(
        find_el(&rt, "del-scrim").expect("scrim").backdrop_blur > 0.0,
        "AlertDialog defaults to Backdrop::Blur"
    );

    // Outside click must NOT dismiss AlertDialog by default.
    rt.pointer_down(10.0, 10.0);
    rt.pointer_up(10.0, 10.0);
    settle(&mut rt);
    assert!(rt.state.open);
    assert_eq!(rt.state.cancelled, 0);

    // Cancel fires on_cancel.
    click_key(&mut rt, "cancel");
    assert!(!rt.state.open);
    assert_eq!(rt.state.cancelled, 1);

    // Reopen and Escape cancels.
    rt.update(|s, _| s.open = true);
    settle(&mut rt);
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.cancelled, 2);

    // Reopen and Confirm fires on_confirm.
    rt.update(|s, _| s.open = true);
    settle(&mut rt);
    click_key(&mut rt, "confirm");
    assert!(!rt.state.open);
    assert_eq!(rt.state.confirmed, 1);
}

#[test]
fn drawer_all_sides_and_dismiss() {
    struct App {
        open: bool,
        side: DrawerSide,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(true);
        let mut layer = Vec::new();
        Drawer::new("dr")
            .open(s.open)
            .side(s.side)
            .backdrop(Backdrop::Blur)
            .title("Inspector")
            .child(text("Drawer contents"))
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .build(k, &mut layer);
        root(col().w_full().h_full(), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: true,
            side: DrawerSide::Right,
            closes: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(true, 1.0),
    );
    settle(&mut rt);

    for side in DrawerSide::ALL {
        assert!(!side.label().is_empty());
        rt.update(|s, _| {
            s.open = true;
            s.side = side;
        });
        settle(&mut rt);
        let panel = find_el(&rt, "dr-drawer").expect("drawer panel");
        assert_eq!(panel.role, "dialog");
        let has_grabber = find_el(&rt, "grabber").is_some();
        assert_eq!(
            has_grabber,
            matches!(side, DrawerSide::Top | DrawerSide::Bottom)
        );
    }

    click_key(&mut rt, "close");
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);

    rt.update(|s, _| {
        s.open = true;
        s.side = DrawerSide::Left;
    });
    settle(&mut rt);
    rt.pointer_down(780.0, 300.0);
    rt.pointer_up(780.0, 300.0);
    settle(&mut rt);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 2);
}

#[test]
fn popover_tooltip_and_hover_card() {
    struct App {
        pop_open: bool,
        tip_open: bool,
        hc_open: bool,
        pop_closes: usize,
        tip_escapes: usize,
        hc_escapes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let p = Popover::new("pop")
            .trigger(el().key("pop-btn").size(80.0, 32.0))
            .title("Details")
            .description("Extra context")
            .placement(Placement::BottomStart)
            .arrow(true)
            .open(s.pop_open)
            .child(text("Popover body"))
            .on_close(|a: &mut App| {
                a.pop_open = false;
                a.pop_closes += 1;
            })
            .build(k, &mut layer);
        let t = Tooltip::new("tip")
            .trigger(el().key("tip-btn").size(80.0, 32.0))
            .label("Save changes")
            .placement(Placement::Top)
            .open(s.tip_open)
            .on_escape(|a: &mut App, _| {
                a.tip_open = false;
                a.tip_escapes += 1;
            })
            .build(k, &mut layer);
        let h = HoverCard::new("hc")
            .trigger(el().key("hc-btn").size(80.0, 32.0))
            .label("Profile preview")
            .placement(Placement::RightTop)
            .open(s.hc_open)
            .child(text("Card content"))
            .on_escape(|a: &mut App, _| {
                a.hc_open = false;
                a.hc_escapes += 1;
            })
            .build(k, &mut layer);
        root(
            col().w_full().h_full().gap(20.0).child(p).child(t).child(h),
            layer,
        )
    }

    let mut rt = Runtime::new(
        App {
            pop_open: false,
            tip_open: true,
            hc_open: false,
            pop_closes: 0,
            tip_escapes: 0,
            hc_escapes: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    let theme = Theme::light();
    let tip = find_el(&rt, "tip-tooltip").expect("tooltip mounted");
    assert_eq!(tip.fill, theme.colors.background_inverse());
    assert!(find_el(&rt, "hc-card").is_none());
    assert!(find_el(&rt, "pop-content").is_none());

    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.tip_open);
    assert_eq!(rt.state.tip_escapes, 1);

    rt.update(|s, _| s.hc_open = true);
    settle(&mut rt);
    assert!(find_el(&rt, "hc-card").is_some());
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.hc_open);
    assert_eq!(rt.state.hc_escapes, 1);

    rt.update(|s, _| s.pop_open = true);
    settle(&mut rt);
    let pop_el = find_el(&rt, "pop-content").expect("pop-content");
    assert!(
        (pop_el.radius - 24.0).abs() < 0.5,
        "Popover default radius should be 24pt, got {}",
        pop_el.radius
    );
    let header_el = find_el(&rt, "header").expect("popover header");
    assert!(
        ((header_el.target[0] - pop_el.target[0]) - 0.0).abs() < 0.5
            && ((header_el.target[1] - pop_el.target[1]) - 0.0).abs() < 0.5,
        "header sits at top of popover"
    );
    let pop_title = find_el(&rt, "title").expect("popover title");
    assert!(
        ((pop_title.target[0] - pop_el.target[0]) - 16.0).abs() < 1.0,
        "Popover default padding should be 16pt, got {}",
        pop_title.target[0] - pop_el.target[0]
    );
    let pop_close = find_el(&rt, "close").expect("popover close pill");
    assert_eq!(pop_close.fill, theme.colors.default.color);
    assert!((pop_close.target[2] - 24.0).abs() < 0.5);
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.pop_open);
    assert_eq!(rt.state.pop_closes, 1);
}

#[test]
fn tooltip_show_arrow_mounts_decorative_pointer() {
    struct App {
        open: bool,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let tip = Tooltip::new("at")
            .trigger(el().key("at-btn").size(80.0, 32.0))
            .label("With arrow")
            .placement(Placement::Bottom)
            .show_arrow(true)
            .open(s.open)
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(40.0).child(tip), layer)
    }

    let mut rt = Runtime::new(
        App { open: true },
        view,
        (400.0, 300.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    assert!(find_el(&rt, "at-tooltip").is_some());
    assert!(find_el(&rt, "arrow").is_some());
}

#[test]
fn dropdown_custom_trigger_wires_on_toggle() {
    struct App {
        open: bool,
        last_action: Option<String>,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let trigger = crate::components::Button::new("Open custom")
            .key("custom-btn")
            .build(k);
        let dd = Dropdown::new("cdd")
            .label("Custom menu")
            .trigger(trigger)
            .open(s.open)
            .item(DropdownItem::new("dup", "Duplicate"))
            .on_toggle(|a: &mut App| a.open = !a.open)
            .on_close(|a: &mut App| a.open = false)
            .on_action(|a: &mut App, id| a.last_action = Some(id.to_owned()))
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(20.0).child(dd), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: false,
            last_action: None,
        },
        view,
        (600.0, 400.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    click_key(&mut rt, "custom-btn");
    assert!(
        rt.state.open,
        "custom trigger must invoke Dropdown::on_toggle"
    );
    assert!(find_el(&rt, "cdd-content").is_some());

    click_key(&mut rt, "cdd-item-dup");
    assert_eq!(rt.state.last_action.as_deref(), Some("dup"));
    assert!(!rt.state.open);
}

#[test]
fn dropdown_section_actions_and_disabled() {
    struct App {
        open: bool,
        last_action: Option<String>,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let dd = Dropdown::new("dd")
            .label("File")
            .open(s.open)
            .section(
                DropdownSection::new([
                    DropdownItem::new("copy", "Copy")
                        .icon(IconName::Copy)
                        .shortcut("⌘C"),
                    DropdownItem::new("locked", "Locked").disabled(true),
                ])
                .title("Edit"),
            )
            .section(DropdownSection::new([DropdownItem::new(
                "delete", "Delete",
            )
            .icon(IconName::Trash2)
            .danger(true)]))
            .on_toggle(|a: &mut App| a.open = !a.open)
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .on_action(|a: &mut App, id| a.last_action = Some(id.to_owned()))
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(20.0).child(dd), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: false,
            last_action: None,
            closes: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    // Trigger toggles menu open.
    click_key(&mut rt, "dd-button");
    assert!(rt.state.open);
    assert_eq!(find_el(&rt, "dd-content").expect("menu").role, "menu");

    // Disabled item does not fire action.
    click_key(&mut rt, "dd-item-locked");
    assert_eq!(rt.state.last_action, None);
    assert!(rt.state.open);

    // Destructive item fires action and closes menu.
    click_key(&mut rt, "dd-item-delete");
    assert_eq!(rt.state.last_action.as_deref(), Some("delete"));
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);
}

#[test]
fn select_pick_and_validation() {
    struct App {
        open: bool,
        selected: Option<String>,
        invalid: bool,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let sel = Select::new("fruit")
            .label("Fruit")
            .placeholder("Choose fruit")
            .error_message("Required")
            .invalid(s.invalid)
            .is_required(true)
            .variant(FieldVariant::Secondary)
            .size(Size::Lg)
            .full_width(true)
            .open(s.open)
            .selected(s.selected.as_deref())
            .options([
                SelectOption::new("apple", "Apple").icon(IconName::Star),
                SelectOption::new("mango", "Mango"),
                SelectOption::new("durian", "Durian").disabled(true),
            ])
            .on_toggle(|a: &mut App| a.open = !a.open)
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .on_select(|a: &mut App, val| a.selected = Some(val.to_owned()))
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(20.0).child(sel), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: false,
            selected: None,
            invalid: true,
            closes: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    assert!(find_el(&rt, "required").is_some(), "is_required renders *");
    click_key(&mut rt, "fruit-field");
    assert!(rt.state.open);
    let trig_w = find_el(&rt, "fruit-field").expect("field").target[2];
    let list_el = find_el(&rt, "fruit-content").expect("listbox");
    assert!(
        trig_w > 500.0,
        "expected wide full_width trigger (>500pt), got {trig_w}"
    );
    assert_eq!(list_el.role, "listbox");
    assert!(
        (list_el.target[2] - trig_w).abs() < 1.0,
        "popup width {} must match trigger width {}",
        list_el.target[2],
        trig_w
    );

    click_key(&mut rt, "fruit-option-durian");
    assert_eq!(rt.state.selected, None);
    assert!(rt.state.open);

    click_key(&mut rt, "fruit-option-mango");
    assert_eq!(rt.state.selected.as_deref(), Some("mango"));
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);
}

#[test]
fn combo_box_filters_with_ecma402_and_selects() {
    struct App {
        open: bool,
        query: TextEdit,
        selected: Option<String>,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let cb = ComboBox::new("drink", &s.query)
            .label("Beverage")
            .open(s.open)
            .selected(s.selected.as_deref())
            .variant(FieldVariant::Primary)
            .size(Size::Md)
            .sensitivity(Sensitivity::Base)
            .options([
                ComboBoxOption::new("cafe", "Café Latte"),
                ComboBoxOption::new("tea", "Green Tea"),
            ])
            .on_edit(|a: &mut App| &mut a.query)
            .on_toggle(|a: &mut App| a.open = !a.open)
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .on_select(|a: &mut App, val| a.selected = Some(val.to_owned()))
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(20.0).child(cb), layer)
    }

    let filter = Filter::new(Sensitivity::Base);
    assert!(ComboBoxOption::new("cafe", "Café Latte").matches(&filter, "cafe"));

    let mut rt = Runtime::new(
        App {
            open: true,
            query: TextEdit::new("cafe"),
            selected: None,
            closes: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    assert!(find_el(&rt, "drink-option-cafe").is_some());
    assert!(find_el(&rt, "drink-option-tea").is_none());
    let field_x = find_el(&rt, "drink-field").expect("drink-field").target[0];
    let input_x = find_el(&rt, "drink-input").expect("drink-input").target[0];
    assert!(
        (input_x - field_x) <= 13.5,
        "ComboBox should not render a leading search icon by default (inset={})",
        input_x - field_x
    );

    // Clicking the input keeps the combo box open.
    click_key(&mut rt, "drink-input");
    assert!(rt.state.open);

    // Selecting matched option updates selection and closes.
    click_key(&mut rt, "drink-option-cafe");
    assert_eq!(rt.state.selected.as_deref(), Some("cafe"));
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);

    // Empty state when nothing matches.
    rt.update(|s, _| {
        s.open = true;
        s.query.text = "zzzz".to_owned();
    });
    settle(&mut rt);
    assert!(find_el(&rt, "drink-empty").is_some());

    // Clicking outside dismisses via passive observer.
    rt.pointer_down(750.0, 550.0);
    rt.pointer_up(750.0, 550.0);
    settle(&mut rt);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 2);
}

#[test]
fn toast_region_renders_actions_dismiss_and_placements() {
    struct App {
        placement: ToastPlacement,
        items: Vec<ToastItem>,
        acted: Vec<String>,
        dismissed: Vec<String>,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        ToastRegion::new()
            .placement(s.placement)
            .items(s.items.clone())
            .on_action(|a: &mut App, id| a.acted.push(id.to_owned()))
            .on_dismiss(|a: &mut App, id| a.dismissed.push(id.to_owned()))
            .build(k, &mut layer);
        root(col().w_full().h_full(), layer)
    }

    let mut rt = Runtime::new(
        App {
            placement: ToastPlacement::BottomEnd,
            items: vec![
                ToastItem::new("ok", "Saved")
                    .description("All changes stored.")
                    .color(Color::Success)
                    .action_label("Undo"),
                ToastItem::new("err", "Failed").color(Color::Danger),
            ],
            acted: Vec::new(),
            dismissed: Vec::new(),
        },
        view,
        (800.0, 600.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    let ok_toast = find_el(&rt, "ok").expect("success toast");
    assert_eq!(ok_toast.role, "status");
    assert!((ok_toast.target[2] - 368.0).abs() < 0.5);
    assert_eq!(find_el(&rt, "err").expect("danger toast").role, "alert");

    click_key(&mut rt, "ok-action");
    assert_eq!(rt.state.acted, vec!["ok".to_owned()]);

    click_key(&mut rt, "err-dismiss");
    assert_eq!(rt.state.dismissed, vec!["err".to_owned()]);

    for p in ToastPlacement::ALL {
        assert!(!p.label().is_empty());
        rt.update(|s, _| s.placement = p);
        settle(&mut rt);
        assert!(find_el(&rt, "toast-region").is_some());
    }

    rt.update(|s, _| s.items.clear());
    settle(&mut rt);
    assert!(find_el(&rt, "toast-region").is_none());
}

#[test]
fn command_palette_filters_groups_and_executes() {
    struct App {
        open: bool,
        query: TextEdit,
        ran: Option<String>,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(true);
        let mut layer = Vec::new();
        CommandPalette::new("cmd", &s.query)
            .open(s.open)
            .backdrop(Backdrop::Blur)
            .group(CommandGroup::new(
                "Navigation",
                [
                    CommandItem::new("settings", "Open Settings")
                        .icon(IconName::Settings)
                        .shortcut("⌘,")
                        .keywords(["preferences", "config"]),
                    CommandItem::new("disabled-cmd", "Locked Action").disabled(true),
                ],
            ))
            .group(CommandGroup::new(
                "Actions",
                [CommandItem::new("copy", "Copy Link").icon(IconName::Copy)],
            ))
            .on_edit(|a: &mut App| &mut a.query)
            .on_select(|a: &mut App, id| a.ran = Some(id.to_owned()))
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .build(k, &mut layer);
        root(col().w_full().h_full(), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: true,
            query: TextEdit::new("pref"),
            ran: None,
            closes: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(true, 1.0),
    );
    settle(&mut rt);

    // Matches via keyword, and first enabled match is highlighted by default.
    let active = find_el(&rt, "cmd-item-settings").expect("active command");
    assert_eq!(active.fill, Theme::dark().colors.default.color);
    assert!(find_el(&rt, "cmd-item-copy").is_none());

    click_key(&mut rt, "cmd-item-settings");
    assert_eq!(rt.state.ran.as_deref(), Some("settings"));
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);

    // Empty state for unmatched query.
    rt.update(|s, _| {
        s.open = true;
        s.query.text = "no-such-command".to_owned();
    });
    settle(&mut rt);
    assert!(find_el(&rt, "cmd-empty").is_some());

    // Esc chip closes palette.
    click_key(&mut rt, "cmd-esc");
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 2);
}

#[test]
fn autocomplete_single_and_multiple_selection_with_filter() {
    use crate::core::SelectionMode;

    struct App {
        open: bool,
        mode: SelectionMode,
        query: TextEdit,
        selected: Vec<String>,
        closes: usize,
        clears: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let ac = Autocomplete::new("ac", &s.query)
            .label("Language")
            .placeholder("Select a language")
            .is_required(true)
            .selection_mode(s.mode)
            .open(s.open)
            .selected_keys(s.selected.clone())
            .options([
                AutocompleteOption::new("rs", "Rust").description("Systems"),
                AutocompleteOption::new("ts", "TypeScript"),
                AutocompleteOption::new("py", "Python").disabled(true),
            ])
            .on_edit(|a: &mut App| &mut a.query)
            .on_toggle(|a: &mut App| a.open = !a.open)
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .on_clear(|a: &mut App| {
                a.query = TextEdit::new("");
                a.clears += 1;
            })
            .on_selection_change(|a: &mut App, keys| a.selected = keys.to_vec())
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(20.0).child(ac), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: false,
            mode: SelectionMode::Single,
            query: TextEdit::new(""),
            selected: Vec::new(),
            closes: 0,
            clears: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    assert!(find_el(&rt, "required").is_some());
    click_key(&mut rt, "ac-field");
    assert!(rt.state.open);
    assert!(find_el(&rt, "ac-content").is_some());
    assert!(find_el(&rt, "ac-search").is_some());

    // Disabled option cannot be picked.
    click_key(&mut rt, "ac-option-py");
    assert!(rt.state.selected.is_empty());
    assert!(rt.state.open);

    // Single selection picks and closes popover.
    click_key(&mut rt, "ac-option-rs");
    assert_eq!(rt.state.selected, vec!["rs".to_owned()]);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);

    // Filter narrows options and clear button resets query.
    rt.update(|s, _| {
        s.open = true;
        s.mode = SelectionMode::Multiple;
        s.query.text = "type".to_owned();
    });
    settle(&mut rt);
    assert!(find_el(&rt, "ac-option-ts").is_some());
    assert!(find_el(&rt, "ac-option-rs").is_none());

    // Multiple selection toggles item and keeps popover open.
    click_key(&mut rt, "ac-option-ts");
    assert_eq!(rt.state.selected, vec!["rs".to_owned(), "ts".to_owned()]);
    assert!(rt.state.open);

    click_key(&mut rt, "ac-clear");
    assert_eq!(rt.state.clears, 1);
    assert!(rt.state.query.text.is_empty());
    assert!(find_el(&rt, "ac-option-rs").is_some());

    // Toggling an already-selected item removes it.
    click_key(&mut rt, "ac-option-rs");
    assert_eq!(rt.state.selected, vec!["ts".to_owned()]);

    // Empty state on unmatched filter.
    rt.update(|s, _| s.query.text = "zzzz".to_owned());
    settle(&mut rt);
    assert!(find_el(&rt, "ac-empty").is_some());

    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 2);
}

fn focused_key<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key)
}

fn press_key_mods<S: 'static>(rt: &mut Runtime<S>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

#[test]
fn modal_focus_trap_tab_cycle_on_key_and_focus_return() {
    struct App {
        open: bool,
        custom_keys: usize,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let bg = crate::components::Button::new("Background")
            .key("bg-btn")
            .build(k);
        let trigger = Modal::new("fm")
            .open(s.open)
            .focus_return("launch-btn")
            .title("Confirm action")
            .child(
                row()
                    .gap(8.0)
                    .child(
                        crate::components::Button::new("Cancel")
                            .key("modal-cancel")
                            .on_press(|a: &mut App| a.open = false)
                            .build(k),
                    )
                    .child(
                        crate::components::Button::new("Apply")
                            .key("modal-primary")
                            .build(k),
                    ),
            )
            .trigger(
                crate::components::Button::new("Launch")
                    .key("launch-btn")
                    .on_press(|a: &mut App| a.open = true)
                    .build(k),
            )
            .on_key(|a: &mut App, ev, _| {
                if matches!(&ev.key, Key::Text(t) if t == "k") {
                    a.custom_keys += 1;
                    return true;
                }
                false
            })
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .build(k, &mut layer);
        root(
            col().w_full().h_full().gap(12.0).child(bg).child(trigger),
            layer,
        )
    }

    let mut rt = Runtime::new(
        App {
            open: false,
            custom_keys: 0,
            closes: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    click_key(&mut rt, "launch-btn");
    assert!(rt.state.open);

    // Tab forward repeatedly stays trapped inside the modal and never focuses bg-btn.
    let mut visited = Vec::new();
    for _ in 0..8 {
        press_key(&mut rt, Key::Tab);
        let fk = focused_key(&rt).expect("focus stays inside modal");
        assert_ne!(fk, "bg-btn", "Tab leaked to background button");
        assert_ne!(fk, "launch-btn", "Tab leaked to trigger behind modal");
        visited.push(fk);
    }
    assert!(visited.iter().any(|k| k == "modal-cancel"));
    assert!(visited.iter().any(|k| k == "modal-primary"));

    // Shift+Tab also stays trapped inside the modal.
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    for _ in 0..6 {
        press_key_mods(&mut rt, Key::Tab, shift);
        let fk = focused_key(&rt).expect("focus stays inside modal on Shift+Tab");
        assert_ne!(fk, "bg-btn", "Shift+Tab leaked to background button");
        assert_ne!(fk, "launch-btn", "Shift+Tab leaked to trigger behind modal");
    }

    // Custom on_key handler receives key events inside the dialog.
    press_key(&mut rt, Key::Text("k".to_owned()));
    assert_eq!(rt.state.custom_keys, 1);

    // Escape closes modal and returns focus to the trigger.
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);
    settle(&mut rt);
    assert_eq!(focused_key(&rt).as_deref(), Some("launch-btn"));
}

#[test]
fn drawer_escape_focus_trap_and_focus_return() {
    struct App {
        open: bool,
        dismissible: bool,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(true);
        let mut layer = Vec::new();
        let outside = crate::components::Button::new("Outside")
            .key("outside-btn")
            .build(k);
        let trigger = Drawer::new("fd")
            .open(s.open)
            .dismissible(s.dismissible)
            .focus_return("open-drawer")
            .title("Inspector")
            .child(
                row()
                    .gap(8.0)
                    .child(
                        crate::components::Button::new("Reset")
                            .key("drawer-reset")
                            .build(k),
                    )
                    .child(
                        crate::components::Button::new("Save")
                            .key("drawer-save")
                            .build(k),
                    ),
            )
            .trigger(
                crate::components::Button::new("Open drawer")
                    .key("open-drawer")
                    .on_press(|a: &mut App| a.open = true)
                    .build(k),
            )
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .build(k, &mut layer);
        root(
            col()
                .w_full()
                .h_full()
                .gap(12.0)
                .child(outside)
                .child(trigger),
            layer,
        )
    }

    let mut rt = Runtime::new(
        App {
            open: false,
            dismissible: true,
            closes: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(true, 1.0),
    );
    settle(&mut rt);

    click_key(&mut rt, "open-drawer");
    assert!(rt.state.open);

    let mut visited = Vec::new();
    for _ in 0..8 {
        press_key(&mut rt, Key::Tab);
        let fk = focused_key(&rt).expect("focus stays inside drawer");
        assert_ne!(fk, "outside-btn", "Tab leaked outside drawer");
        assert_ne!(fk, "open-drawer", "Tab leaked to trigger behind drawer");
        visited.push(fk);
    }
    assert!(visited.iter().any(|k| k == "drawer-reset"));
    assert!(visited.iter().any(|k| k == "drawer-save"));

    // Escape closes drawer and returns focus to open-drawer.
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);
    settle(&mut rt);
    assert_eq!(focused_key(&rt).as_deref(), Some("open-drawer"));

    // Non-dismissible drawer blocks Escape.
    rt.update(|s, _| {
        s.open = true;
        s.dismissible = false;
    });
    settle(&mut rt);
    press_key(&mut rt, Key::Escape);
    assert!(rt.state.open);
    assert_eq!(rt.state.closes, 1);
}

#[test]
fn select_keyboard_open_tab_skip_disabled_and_escape() {
    struct App {
        open: bool,
        selected: Option<String>,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let sel = Select::new("sel")
            .label("Environment")
            .open(s.open)
            .selected(s.selected.as_deref())
            .options([
                SelectOption::new("dev", "Development"),
                SelectOption::new("locked", "Locked").disabled(true),
                SelectOption::new("prod", "Production"),
            ])
            .on_toggle(|a: &mut App| a.open = !a.open)
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .on_select(|a: &mut App, val| a.selected = Some(val.to_owned()))
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(20.0).child(sel), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: false,
            selected: None,
            closes: 0,
        },
        view,
        (600.0, 400.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    // Focus trigger via Tab and open via Space.
    press_key(&mut rt, Key::Tab);
    assert_eq!(focused_key(&rt).as_deref(), Some("sel-field"));
    press_key(&mut rt, Key::Text(" ".to_owned()));
    assert!(rt.state.open);
    assert!(find_el(&rt, "sel-content").is_some());

    // Tabbing through options visits enabled options and skips disabled "locked".
    let mut visited = Vec::new();
    for _ in 0..4 {
        press_key(&mut rt, Key::Tab);
        let fk = focused_key(&rt).expect("option focused");
        assert_ne!(fk, "sel-option-locked", "disabled option must be skipped");
        visited.push(fk);
        if visited.last().map(String::as_str) == Some("sel-option-prod") {
            break;
        }
    }
    assert_eq!(focused_key(&rt).as_deref(), Some("sel-option-prod"));

    // Enter selects the focused option and closes the listbox.
    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.selected.as_deref(), Some("prod"));
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);

    // Reopen and press Escape: closes cleanly without mutating selection.
    rt.update(|s, _| s.open = true);
    settle(&mut rt);
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.selected.as_deref(), Some("prod"));
    assert_eq!(rt.state.closes, 2);
}

#[test]
fn command_palette_autofocus_typing_keyboard_execute_and_escape() {
    struct App {
        open: bool,
        query: TextEdit,
        ran: Option<String>,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(true);
        let mut layer = Vec::new();
        CommandPalette::new("cmd", &s.query)
            .open(s.open)
            .group(CommandGroup::new(
                "Commands",
                [
                    CommandItem::new("disabled", "Deploy Disabled").disabled(true),
                    CommandItem::new("deploy", "Deploy Release"),
                    CommandItem::new("theme", "Toggle Theme"),
                ],
            ))
            .on_edit(|a: &mut App| &mut a.query)
            .on_select(|a: &mut App, id| a.ran = Some(id.to_owned()))
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .build(k, &mut layer);
        root(col().w_full().h_full(), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: true,
            query: TextEdit::new(""),
            ran: None,
            closes: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(true, 1.0),
    );
    settle(&mut rt);

    // Autofocus lands inside the search input on mount.
    assert_eq!(focused_key(&rt).as_deref(), Some("cmd-input"));

    // Typing filters the results list directly.
    for ch in "deploy".chars() {
        press_key(&mut rt, Key::Text(ch.to_string()));
    }
    assert_eq!(rt.state.query.text, "deploy");
    assert!(find_el(&rt, "cmd-item-deploy").is_some());
    assert!(find_el(&rt, "cmd-item-theme").is_none());

    // Tab skips disabled items and reaches the enabled match.
    for _ in 0..4 {
        press_key(&mut rt, Key::Tab);
        let fk = focused_key(&rt).expect("focus inside command palette");
        assert_ne!(fk, "cmd-item-disabled", "disabled command must be skipped");
        if fk == "cmd-item-deploy" {
            break;
        }
    }
    assert_eq!(focused_key(&rt).as_deref(), Some("cmd-item-deploy"));

    // Enter executes the focused command and closes the palette.
    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.ran.as_deref(), Some("deploy"));
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);

    // Reopen and Escape closes while search input is focused.
    rt.update(|s, _| s.open = true);
    settle(&mut rt);
    assert_eq!(focused_key(&rt).as_deref(), Some("cmd-input"));
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 2);
}

#[test]
fn dropdown_keyboard_tab_enter_skip_disabled_and_escape() {
    struct App {
        open: bool,
        last_action: Option<String>,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let dd = Dropdown::new("kdd")
            .label("Actions")
            .open(s.open)
            .section(DropdownSection::new([
                DropdownItem::new("locked", "Locked").disabled(true),
                DropdownItem::new("rename", "Rename"),
                DropdownItem::new("archive", "Archive"),
            ]))
            .on_toggle(|a: &mut App| a.open = !a.open)
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .on_action(|a: &mut App, id| a.last_action = Some(id.to_owned()))
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(20.0).child(dd), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: false,
            last_action: None,
            closes: 0,
        },
        view,
        (640.0, 420.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    click_key(&mut rt, "kdd-button");
    assert!(rt.state.open);

    let mut reached_rename = false;
    for _ in 0..4 {
        press_key(&mut rt, Key::Tab);
        let fk = focused_key(&rt).expect("focus inside dropdown");
        assert_ne!(fk, "kdd-item-locked", "disabled item must be skipped");
        if fk == "kdd-item-rename" {
            reached_rename = true;
            break;
        }
    }
    assert!(reached_rename, "Tab should reach kdd-item-rename");

    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.last_action.as_deref(), Some("rename"));
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);

    rt.update(|s, _| s.open = true);
    settle(&mut rt);
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 2);
}

#[test]
fn combobox_keyboard_filter_tab_enter_and_escape() {
    struct App {
        open: bool,
        query: TextEdit,
        selected: Option<String>,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let cb = ComboBox::new("kcb", &s.query)
            .label("Framework")
            .open(s.open)
            .selected(s.selected.as_deref())
            .options([
                ComboBoxOption::new("locked", "Rune Locked").disabled(true),
                ComboBoxOption::new("rune", "Rune Native"),
                ComboBoxOption::new("web", "WebAssembly"),
            ])
            .on_edit(|a: &mut App| &mut a.query)
            .on_toggle(|a: &mut App| a.open = !a.open)
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .on_select(|a: &mut App, val| a.selected = Some(val.to_owned()))
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(20.0).child(cb), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: true,
            query: TextEdit::new(""),
            selected: None,
            closes: 0,
        },
        view,
        (640.0, 420.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    rt.update(|_, tx| tx.focus("kcb-input", true));
    rt.frame(0.0);
    for ch in "rune".chars() {
        press_key(&mut rt, Key::Text(ch.to_string()));
    }
    assert!(find_el(&rt, "kcb-option-rune").is_some());
    assert!(find_el(&rt, "kcb-option-web").is_none());

    let mut reached = false;
    for _ in 0..4 {
        press_key(&mut rt, Key::Tab);
        let fk = focused_key(&rt).expect("focus inside combobox");
        assert_ne!(fk, "kcb-option-locked", "disabled option must be skipped");
        if fk == "kcb-option-rune" {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab should reach kcb-option-rune");

    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.selected.as_deref(), Some("rune"));
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);

    rt.update(|s, _| s.open = true);
    settle(&mut rt);
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 2);
}

#[test]
fn autocomplete_keyboard_filter_enter_multi_and_escape() {
    struct App {
        open: bool,
        query: TextEdit,
        selected: Vec<String>,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let ac = Autocomplete::new("kac", &s.query)
            .label("Languages")
            .open(s.open)
            .selection_mode(crate::core::SelectionMode::Multiple)
            .selected_keys(s.selected.clone())
            .options([
                AutocompleteOption::new("rs", "Rust"),
                AutocompleteOption::new("ts", "TypeScript"),
                AutocompleteOption::new("go", "Go"),
            ])
            .on_edit(|a: &mut App| &mut a.query)
            .on_toggle(|a: &mut App| a.open = !a.open)
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .on_selection_change(|a: &mut App, keys| a.selected = keys.to_vec())
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(20.0).child(ac), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: true,
            query: TextEdit::new(""),
            selected: Vec::new(),
            closes: 0,
        },
        view,
        (640.0, 420.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    rt.update(|_, tx| tx.focus("kac-input", true));
    rt.frame(0.0);
    for ch in "rust".chars() {
        press_key(&mut rt, Key::Text(ch.to_string()));
    }
    assert!(find_el(&rt, "kac-option-rs").is_some());
    assert!(find_el(&rt, "kac-option-ts").is_none());

    let mut reached = false;
    for _ in 0..4 {
        press_key(&mut rt, Key::Tab);
        if focused_key(&rt).as_deref() == Some("kac-option-rs") {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab should reach kac-option-rs");

    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.selected, vec!["rs".to_owned()]);
    assert!(rt.state.open, "Multiple mode keeps popover open on Enter");

    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);
}

#[test]
fn alert_dialog_focus_trap_escape_and_focus_return() {
    struct App {
        open: bool,
        confirmed: usize,
        cancelled: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let outside = crate::components::Button::new("Outside")
            .key("ad-outside")
            .build(k);
        let ad = AlertDialog::new("kad")
            .open(s.open)
            .focus_return("open-alert")
            .title("Remove workspace?")
            .description("This cannot be undone.")
            .cancel_label("Keep")
            .confirm_label("Remove")
            .trigger(
                crate::components::Button::new("Open alert")
                    .key("open-alert")
                    .on_press(|a: &mut App| a.open = true)
                    .build(k),
            )
            .on_cancel(|a: &mut App| {
                a.open = false;
                a.cancelled += 1;
            })
            .on_confirm(|a: &mut App| {
                a.open = false;
                a.confirmed += 1;
            })
            .build(k, &mut layer);
        root(
            col().w_full().h_full().gap(12.0).child(outside).child(ad),
            layer,
        )
    }

    let mut rt = Runtime::new(
        App {
            open: false,
            confirmed: 0,
            cancelled: 0,
        },
        view,
        (800.0, 600.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    click_key(&mut rt, "open-alert");
    assert!(rt.state.open);

    // Tab and Shift+Tab remain trapped inside the AlertDialog.
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    let mut visited = Vec::new();
    for _ in 0..6 {
        press_key(&mut rt, Key::Tab);
        let fk = focused_key(&rt).expect("focus stays inside alert dialog");
        assert_ne!(fk, "ad-outside");
        assert_ne!(fk, "open-alert");
        visited.push(fk);
    }
    assert!(visited.iter().any(|k| k == "cancel"));
    assert!(visited.iter().any(|k| k == "confirm"));
    for _ in 0..4 {
        press_key_mods(&mut rt, Key::Tab, shift);
        let fk = focused_key(&rt).expect("focus stays inside alert dialog on Shift+Tab");
        assert_ne!(fk, "ad-outside");
        assert_ne!(fk, "open-alert");
    }

    // Outside click does not dismiss AlertDialog.
    rt.pointer_down(10.0, 10.0);
    rt.pointer_up(10.0, 10.0);
    settle(&mut rt);
    assert!(rt.state.open);

    // Escape cancels and returns focus to trigger.
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.cancelled, 1);
    settle(&mut rt);
    assert_eq!(focused_key(&rt).as_deref(), Some("open-alert"));

    // Confirm closes and returns focus to trigger.
    click_key(&mut rt, "open-alert");
    click_key(&mut rt, "confirm");
    assert!(!rt.state.open);
    assert_eq!(rt.state.confirmed, 1);
    settle(&mut rt);
    assert_eq!(focused_key(&rt).as_deref(), Some("open-alert"));
}

#[test]
fn popover_keyboard_escape_and_focus_return() {
    struct App {
        open: bool,
        actions: usize,
        closes: usize,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let pop = Popover::new("kpop")
            .open(s.open)
            .focus_return_key("kpop-btn")
            .title("Quick settings")
            .trigger(
                crate::components::Button::new("Open popover")
                    .key("kpop-btn")
                    .on_press(|a: &mut App| a.open = !a.open)
                    .build(k),
            )
            .child(
                crate::components::Button::new("Apply")
                    .key("kpop-apply")
                    .on_press(|a: &mut App| a.actions += 1)
                    .build(k),
            )
            .on_close(|a: &mut App| {
                a.open = false;
                a.closes += 1;
            })
            .build(k, &mut layer);
        root(col().w_full().h_full().padding(20.0).child(pop), layer)
    }

    let mut rt = Runtime::new(
        App {
            open: false,
            actions: 0,
            closes: 0,
        },
        view,
        (640.0, 420.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    click_key(&mut rt, "kpop-btn");
    assert!(rt.state.open);

    // Focus inner action button via keyboard and activate it.
    let mut reached_apply = false;
    for _ in 0..5 {
        press_key(&mut rt, Key::Tab);
        if focused_key(&rt).as_deref() == Some("kpop-apply") {
            reached_apply = true;
            break;
        }
    }
    assert!(reached_apply, "Tab should reach kpop-apply inside popover");
    press_key(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(rt.state.actions, 1);

    // Escape closes popover and returns focus to trigger.
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.closes, 1);
    settle(&mut rt);
    assert_eq!(focused_key(&rt).as_deref(), Some("kpop-btn"));
}

#[test]
fn autocomplete_large_selection_marks_rows_and_toggles_in_order() {
    struct App {
        query: TextEdit,
        selected: Vec<String>,
    }

    fn view(s: &App, _: &mut rune::Cx<App>) -> El {
        let mut layer = Vec::new();
        let ac = Autocomplete::new("big", &s.query)
            .open(true)
            .max_height(2_000.0)
            .selection_mode(crate::core::SelectionMode::Multiple)
            .selected_keys(s.selected.clone())
            .options((0..14).map(|i| AutocompleteOption::new(format!("k{i}"), format!("Item {i}"))))
            .on_selection_change(|a: &mut App, keys| a.selected = keys.to_vec())
            .build(kit(false), &mut layer);
        root(col().w_full().h_full().padding(20.0).child(ac), layer)
    }

    let keys = |ids: &[usize]| ids.iter().map(|i| format!("k{i}")).collect::<Vec<_>>();
    let mut rt = Runtime::new(
        App {
            query: TextEdit::new(""),
            selected: keys(&[11, 10, 9, 8, 7, 6, 5, 4, 3, 2]),
        },
        view,
        (800.0, 1_200.0),
        Env::new(false, 1.0),
    );
    settle(&mut rt);

    click_key(&mut rt, "big-option-k7");
    assert_eq!(rt.state.selected, keys(&[11, 10, 9, 8, 6, 5, 4, 3, 2]));
    click_key(&mut rt, "big-option-k0");
    assert_eq!(rt.state.selected, keys(&[11, 10, 9, 8, 6, 5, 4, 3, 2, 0]));

    let a11y = rt.accessibility_json().to_string();
    assert_eq!(a11y.matches("\"selected\"").count(), 10, "{a11y}");
}

#[test]
fn command_item_matches_label_group_description_and_keywords() {
    let filter = Filter::new(Sensitivity::Base);
    let item = CommandItem::new("open", "Öffnen")
        .description("Opens a file")
        .keywords(["load", "Café"]);
    for (group, query, expected) in [
        ("Files", "offnen", true),
        ("Files", "FILES", true),
        ("Files", "a file", true),
        ("Files", "cafe", true),
        ("Files", "close", false),
        ("", "files", false),
        ("", "  ", true),
    ] {
        assert_eq!(
            item.matches(&filter, group, query),
            expected,
            "`{query}` in group `{group}`"
        );
    }
}
