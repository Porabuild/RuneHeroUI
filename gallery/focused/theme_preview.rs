//! Compact live Theme Studio preview stage for `?component=theme-preview`.

use rune::{col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Alert, AlertStatus, Badge, BadgeVariant, Button, Card, CardContent, CardDescription,
    CardHeader, CardTitle, CardVariant, Chip, ChipVariant, Color, Input, ProgressBar, Size, Switch,
    Variant,
};

use crate::state::GalleryState;
use crate::ui::wrap_row;

use super::FocusedDemo;

/// Renders a compact, interactive theme showcase designed to fit comfortably inside ~726×420.
pub fn render(s: &GalleryState, k: &Kit) -> FocusedDemo {
    let summary = if let Some(spec) = s.custom_theme {
        let mode = if spec.vibrant { "vibrant" } else { "standard" };
        format!(
            "OKLCH({:.2}, {:.2}, {:.0}°) · radius {:.0} · border {:.1} · {mode}",
            spec.l, spec.c, spec.h, spec.radius, spec.border_width
        )
    } else {
        format!("Preset: {} · live HeroUI tokens", s.accent.label())
    };
    let palette_label = if s.custom_theme.is_some_and(|spec| spec.vibrant) {
        "Vibrant"
    } else {
        "Standard"
    };

    let header_row = row()
        .key("tp-header-row")
        .w_full()
        .gap(12.0)
        .center_y()
        .justify_between()
        .child(
            col()
                .gap(2.0)
                .grow(1.0)
                .min_w(0.0)
                .child(CardTitle::new("Theme Studio Preview").build(k))
                .child(CardDescription::new(summary).build(k)),
        )
        .child(
            row()
                .key("tp-badges")
                .gap(8.0)
                .center_y()
                .shrink()
                .child(
                    Chip::new("Accent")
                        .key("tp-accent-chip")
                        .variant(ChipVariant::Soft)
                        .color(Color::Accent)
                        .size(Size::Sm)
                        .is_disabled(s.focused_disabled)
                        .build(k),
                )
                .child(
                    Badge::new(palette_label)
                        .key("tp-accent-badge")
                        .variant(BadgeVariant::Soft)
                        .color(Color::Accent)
                        .build(k),
                ),
        );

    let buttons = wrap_row("tp-buttons", 8.0)
        .child(
            Button::new("Primary")
                .key("tp-btn-primary")
                .variant(Variant::Primary)
                .size(Size::Sm)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .on_press(|st: &mut GalleryState| {
                    st.btn_presses += 1;
                    st.btn_last_action = "Theme preview: Primary".to_owned();
                })
                .build(k),
        )
        .child(
            Button::new("Secondary")
                .key("tp-btn-secondary")
                .variant(Variant::Secondary)
                .size(Size::Sm)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .on_press(|st: &mut GalleryState| {
                    st.btn_presses += 1;
                    st.btn_last_action = "Theme preview: Secondary".to_owned();
                })
                .build(k),
        )
        .child(
            Button::new("Outline")
                .key("tp-btn-outline")
                .variant(Variant::Outline)
                .size(Size::Sm)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .on_press(|st: &mut GalleryState| {
                    st.btn_presses += 1;
                    st.btn_last_action = "Theme preview: Outline".to_owned();
                })
                .build(k),
        )
        .child(
            Button::new("Ghost")
                .key("tp-btn-ghost")
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .on_press(|st: &mut GalleryState| {
                    st.btn_presses += 1;
                    st.btn_last_action = "Theme preview: Ghost".to_owned();
                })
                .build(k),
        )
        .child(
            Button::new("Danger")
                .key("tp-btn-danger")
                .variant(Variant::Danger)
                .size(Size::Sm)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .on_press(|st: &mut GalleryState| {
                    st.btn_presses += 1;
                    st.btn_last_action = "Theme preview: Danger".to_owned();
                })
                .build(k),
        );

    let controls_row = row()
        .key("tp-controls")
        .w_full()
        .gap(16.0)
        .flex_wrap()
        .center_y()
        .child(
            col().grow(1.0).min_w(220.0).child(
                Input::new(&s.form_name)
                    .key("tp-input")
                    .placeholder("Display name")
                    .is_disabled(s.focused_disabled)
                    .is_invalid(s.focused_invalid)
                    .on_edit(|st: &mut GalleryState| &mut st.form_name)
                    .build(k),
            ),
        )
        .child(
            Switch::new(s.form_switch_on)
                .key("tp-switch")
                .label("Live theme tokens")
                .color(Color::Accent)
                .is_disabled(s.focused_disabled)
                .on_change(|st: &mut GalleryState, on: bool| st.form_switch_on = on)
                .build(k),
        );

    let progress = ProgressBar::new(s.form_slider)
        .key("tp-progress")
        .label("Accent coverage")
        .show_value_label(true)
        .color(Color::Accent)
        .build(k);

    let alert = Alert::new("Accent, radius, border, and soft mixes update live")
        .key("tp-alert")
        .status(AlertStatus::Accent)
        .description("Edit any OKLCH slider or preset in Theme Studio to inspect real Rune output.")
        .build(k);

    let card = Card::new()
        .key("focused-theme-preview")
        .variant(CardVariant::Default)
        .w_full()
        .header(CardHeader::new().child(header_row).build(k))
        .content(
            CardContent::new()
                .gap(14.0)
                .child(buttons)
                .child(controls_row)
                .child(progress)
                .child(alert)
                .build(k),
        )
        .build(k);

    FocusedDemo::center(col().w(640.0).max_w_full().child(card))
}
