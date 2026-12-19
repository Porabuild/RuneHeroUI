//! Minimal RuneHeroUI app: a HeroUI v3 card, switch, button, chip, icon, and typography.
//!
//! `cargo run --example hello` opens the window;
//! `-- --snap hello.png --scene on` renders it headless.

use rune::{AppSpec, Cx, El, col, row, spacer};
use rune_heroui::{
    Button, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, Chip,
    ChipVariant, Color, Heading, HeroIcon, HeroIconSize, IconName, Size, Switch, Text, TextColor,
    TextSize, Variant, root, theme,
};

#[derive(Default)]
struct State {
    on: bool,
    presses: usize,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = theme::kit(cx.system_dark());
    let layer = Vec::new();

    let status_chip = Chip::new(if s.on { "On" } else { "Off" })
        .key("status-chip")
        .variant(ChipVariant::Soft)
        .color(if s.on { Color::Success } else { Color::Default })
        .size(Size::Sm)
        .build(k);

    let header = CardHeader::new()
        .gap(4.0)
        .child(
            CardTitle::empty()
                .child(Heading::h5("RuneHeroUI").key("title").build(k))
                .child(spacer())
                .child(status_chip)
                .build(k),
        )
        .child(
            CardDescription::new("HeroUI v3 components rendered on Rune's reactive engine.")
                .build(k),
        )
        .build(k);

    let status_row = row()
        .w_full()
        .items_center()
        .gap(10.0)
        .child(
            HeroIcon::new(if s.on { IconName::Sun } else { IconName::Moon })
                .key("mode-icon")
                .size(HeroIconSize::Lg)
                .role_color(if s.on { Color::Warning } else { Color::Accent })
                .build(k),
        )
        .child(
            Text::new(if s.on {
                "Studio lights are on."
            } else {
                "Studio lights are dimmed."
            })
            .size(TextSize::Sm)
            .color(TextColor::Muted)
            .build(k),
        );

    let content = CardContent::new()
        .gap(14.0)
        .child(status_row)
        .child(
            Switch::new(s.on)
                .key("switch")
                .label("Studio lights")
                .description("Toggle ambient illumination.")
                .color(Color::Success)
                .on_toggle(|s: &mut State| s.on = !s.on)
                .build(k),
        )
        .build(k);

    let footer = CardFooter::new()
        .child(
            Text::new(format!("Presses: {}", s.presses))
                .key("press-count")
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .build(k),
        )
        .child(spacer())
        .child(
            Button::new("Toggle")
                .key("toggle-btn")
                .variant(Variant::Primary)
                .size(Size::Sm)
                .leading_icon(IconName::Sparkles)
                .on_press(|s: &mut State| {
                    s.on = !s.on;
                    s.presses += 1;
                })
                .build(k),
        )
        .build(k);

    let card = Card::new()
        .key("hello-card")
        .w(380.0)
        .padding(20.0)
        .gap(16.0)
        .header(header)
        .content(content)
        .footer(footer)
        .build(k);

    let body = col()
        .key("page")
        .w_full()
        .h_full()
        .center()
        .padding(24.0)
        .fill(k.c.page)
        .child(card);

    root(body, layer)
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[("on", |s| s.on = true)],
        ..AppSpec::new("Hello — RuneHeroUI", (460.0, 340.0), State::default, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("element `{key}` not found"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }

    fn run_interaction(dark: bool) -> rune::Color {
        let mut rt = Runtime::new(State::default(), view, (460.0, 340.0), Env::new(dark, 1.0));
        rt.frame(0.0);
        rt.settle_all();
        rt.frame(1.0 / 60.0);

        let page_fill = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("page"))
            .expect("page root")
            .fill;

        assert!(!rt.state.on);
        assert_eq!(rt.state.presses, 0);
        assert!(rt.find("hello-card").is_some());
        assert!(rt.find("status-chip").is_some());
        assert!(rt.find("mode-icon").is_some());

        click_key(&mut rt, "switch");
        assert!(rt.state.on);

        click_key(&mut rt, "switch");
        assert!(!rt.state.on);

        click_key(&mut rt, "toggle-btn");
        assert!(rt.state.on);
        assert_eq!(rt.state.presses, 1);

        click_key(&mut rt, "toggle-btn");
        assert!(!rt.state.on);
        assert_eq!(rt.state.presses, 2);

        page_fill
    }

    #[test]
    fn switch_and_button_work_in_light_and_dark_mode() {
        let light_bg = run_interaction(false);
        let dark_bg = run_interaction(true);
        assert_ne!(light_bg, dark_bg, "light and dark pages use distinct fills");
    }
}
